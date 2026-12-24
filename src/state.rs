use super::*;

pub(crate) struct State {
  _directory: Option<TempDir>,
  pub(crate) count: Option<usize>,
  pub(crate) disk: Disk,
  pub(crate) document: Document,
  epoch: u64,
  pub(crate) error: Option<String>,
  pub(crate) find: Find,
  grep: Option<f64>,
  pub(crate) library: Library,
  pub(crate) notice: Option<String>,
  pub(crate) now: fn() -> LocalTime,
  opening: Option<Opening>,
  pub(crate) overlay: Option<Overlay>,
  places: BTreeMap<Name, Place>,
  pub(crate) recent: Vec<Name>,
  retry: f64,
  pub(crate) serial: u64,
  pub(crate) setting: Option<Setting>,
  pub(crate) settings: Settings,
  sought: u64,
  pub(crate) storage: Storage,
  pub(crate) switcher: Switcher,
  unsaved: BTreeMap<u64, Save>,
  #[cfg(target_os = "macos")]
  pub(crate) update: Option<Update>,
  pub(crate) upgrade: Option<Upgrade>,
  pub(crate) warned: Option<Leaving>,
  watch: f64,
}

impl State {
  const DEBOUNCE: f64 = 0.5;
  pub(crate) const EDITOR: &str = "editor";
  const GREP: WakeKey = WakeKey::new(3);
  pub(crate) const MENU: &str = "switcher-list";
  pub(crate) const NAME: &str = "nagi";
  const RETRY: f64 = 2.0;
  const RETRYING: WakeKey = WakeKey::new(4);
  const SAVE: WakeKey = WakeKey::new(1);
  const TYPING: f64 = 0.15;
  const WATCH: WakeKey = WakeKey::new(2);
  const WATCHING: f64 = 2.0;

  pub(crate) fn adjust(&mut self, setting: Setting, index: usize) {
    self.setting = self.setting.map(|_| setting);
    self.settings.select(setting, index);
    self.recount();
    self.persist();
  }

  fn apply(&mut self, reply: Reply, tx: &mut Tx) -> bool {
    match reply {
      Reply::Checked { modified, name } => {
        self.checked(modified, name);
        false
      }
      Reply::Configured { result: Err(error) } => {
        self.fail(&error);
        true
      }
      Reply::Configured { result: Ok(()) }
      | Reply::Trashed { result: Ok(()) } => false,
      Reply::Found {
        result: Err(error), ..
      }
      | Reply::Loaded {
        result: Err(error), ..
      }
      | Reply::Trashed { result: Err(error) } => {
        self.fail(&error);
        self.scan();
        true
      }
      Reply::Found {
        result: Ok(hits),
        serial,
      } => self.found(hits, serial),
      Reply::Loaded {
        epoch,
        modified,
        name,
        result: Ok(text),
      } => self.loaded(epoch, modified, &name, text, tx),
      Reply::Opened { launch } => {
        self.opened(launch, tx);
        true
      }
      Reply::Saved {
        forked: _,
        modified: _,
        result: Err(error),
        save,
      } => {
        self.refused(save, tx);
        self.fail(&error);
        true
      }
      Reply::Saved {
        forked,
        modified,
        result: Ok(saved),
        save,
      } => self.saved(&save, forked, modified, &saved),
      Reply::Scanned { epoch, result: _ } if epoch != self.epoch => {
        self.scan();
        false
      }
      Reply::Scanned {
        epoch: _,
        result: Err(error),
      } => {
        self.fail(&error);
        true
      }
      Reply::Scanned {
        epoch: _,
        result: Ok(library),
      } => {
        self.scanned(library);
        true
      }
    }
  }

  pub(crate) fn browse(&mut self, tx: &mut Tx) {
    let options = FileDialogOptions {
      directory: Some(self.library.root().into()),
      title: "Notes folder".into(),
      ..FileDialogOptions::default()
    };

    tx.open_folder(options, |s: &mut Self, result, _| match result {
      Err(error) => s.fail(&error),
      Ok(None) => {}
      Ok(Some(path)) => match Utf8PathBuf::from_path_buf(path) {
        Err(path) => s.fail(&error::PathUnicode { path }.build()),
        Ok(root) => s.relocate(root),
      },
    });
  }

  fn checked(&mut self, modified: Option<SystemTime>, name: Name) {
    if self.document.name() == Some(&name) && self.document.modified != modified
    {
      if modified.is_none() {
        self.document.modified = None;
      } else if self.document.changes == Changes::Saved {
        self.load(name);
      }
    }
  }

  fn choose(&mut self, force: bool, tx: &mut Tx) {
    let entry = if force {
      self.switcher.name().map(Entry::Create)
    } else {
      self.switcher.entries.get(self.switcher.selected).cloned()
    };

    let text = self.switcher.edit.text.trim().to_owned();

    self.dismiss(tx);

    if !matches!(entry, None | Some(Entry::Command(_))) {
      self.setting = None;
    }

    match entry {
      None => {}
      Some(Entry::Command(command)) => self.run(command, tx),
      Some(Entry::Create(name)) => self.create(name, tx),
      Some(Entry::Hit(Hit { name, .. })) => {
        self.open(name, Some(text), tx);
      }
      Some(Entry::Note(name)) => self.open(name, None, tx),
    }
  }

  fn clock() -> LocalTime {
    let elapsed = SystemTime::now()
      .duration_since(SystemTime::UNIX_EPOCH)
      .unwrap_or_default();

    LocalTime::at(i64::try_from(elapsed.as_millis()).unwrap_or_default())
  }

  fn conclude(&mut self, tx: &mut Tx) {
    self.overlay = None;

    self.select();

    tx.focus(Self::EDITOR, false);
  }

  fn configure(&mut self, tx: &mut Tx) {
    self.setting = if self.setting.is_some() {
      tx.focus(Self::EDITOR, false);
      None
    } else {
      self.overlay = None;
      Some(Setting::ALL[0])
    };
  }

  fn create(&mut self, name: Name, tx: &mut Tx) {
    if self.library.contains(&name) {
      self.open(name, None, tx);
      return;
    }

    if !self.depart() {
      return;
    }

    self.present(Document::new(Title::Given(name.clone()), String::new()), tx);

    self.store(None, name);
  }

  pub(crate) fn demo() -> Self {
    match Self::seed() {
      Err(error) => Self::new(Launch {
        error: Some(format!("failed to create demo library: {error}")),
        ..Launch::of(Library::new(""))
      }),
      Ok((directory, root)) => Self {
        _directory: Some(directory),
        ..Self::new(Launch::new(root))
      },
    }
  }

  fn depart(&mut self) -> bool {
    let refused = matches!(self.document.changes, Changes::Refused(_));

    self.save();

    !refused || self.warned.replace(Leaving::Page) == Some(Leaving::Page)
  }

  fn discard(&mut self, tx: &mut Tx) {
    let Some(Entry::Note(name)) =
      self.switcher.entries.get(self.switcher.selected).cloned()
    else {
      return;
    };

    if !mem::replace(&mut self.switcher.armed, true) {
      return;
    }

    let (document, name) = if self.document.name() == Some(&name) {
      if matches!(self.document.changes, Changes::Refused(_)) {
        self.document.changes = Changes::Saved;
      }

      self.save();

      let document = self.serial;

      let name = self.document.name().cloned().unwrap_or(name);

      self.present(Document::new(Title::Untitled, String::new()), tx);

      (Some(document), name)
    } else {
      (None, name)
    };

    self.library.forget(&name);

    self.opening.take_if(|opening| opening.name == name);

    self.places.remove(&name);

    self.epoch += 1;

    self.recent.retain(|recent| *recent != name);

    self.unsaved.retain(|_, save| save.name != name);

    self.disk.send(Request::Trash {
      document,
      name,
      root: self.library.root().into(),
    });

    if document.is_some()
      && let Some(note) = self.library.notes().first()
    {
      self.open(note.name.clone(), None, tx);
    }

    let selected = self.switcher.selected;

    self.switcher.search(&self.library, self.document.name());

    self.switcher.selected =
      selected.min(self.switcher.entries.len().saturating_sub(1));
  }

  pub(crate) fn dismiss(&mut self, tx: &mut Tx) {
    self.overlay = None;
    tx.focus(Self::EDITOR, false);
  }

  pub(crate) fn edited(&mut self, tx: &mut Tx) {
    let due = tx.clock() + Self::DEBOUNCE;

    self.document.edited(due);

    self.warned = None;

    if self.overlay == Some(Overlay::Find) {
      self
        .find
        .search(&self.document.edit.text, self.document.edit.focus);
    } else {
      self.find.matches.clear();
    }

    tx.wake_at_key(Self::SAVE, due);
  }

  fn fail(&mut self, error: &(dyn std::error::Error + 'static)) {
    self.error = Some(Report(error).to_string());
  }

  fn flush(&mut self, tx: &mut Tx) {
    self.save();
    self.settle(tx);
    self.resend();
    self.settle(tx);
  }

  pub(crate) fn focus(&mut self, focused: bool, _tx: &mut Tx) {
    if !focused {
      self.save();
      return;
    }

    self.scan();

    if self.document.changes == Changes::Saved
      && let Some(name) = self.document.name().cloned()
    {
      self.load(name);
    }
  }

  fn found(&mut self, hits: Vec<Hit>, serial: u64) -> bool {
    if serial != self.sought || self.overlay != Some(Overlay::Menu) {
      return false;
    }

    self
      .switcher
      .found(hits, &self.library, self.document.name());

    true
  }

  fn fresh(&mut self, tx: &mut Tx) {
    self.dismiss(tx);

    if !self.depart() {
      return;
    }

    if self.document.name().is_some() || !self.document.edit.text.is_empty() {
      self.present(Document::new(Title::Untitled, String::new()), tx);
    }
  }

  pub(crate) fn headless(self, size: (f32, f32)) -> Runtime<Self> {
    let mut runtime = Runtime::new(
      self,
      view::view,
      size,
      Env {
        scale: 2.0,
        system_dark: false,
      },
    );

    runtime.hooks.on_key_capture = Some(Self::key);

    runtime.update(|_, tx| {
      for font in typography::FONTS {
        tx.add_static_font(font);
      }

      tx.set_font_families(typography::FAMILIES.0, typography::FAMILIES.1);
    });

    runtime.frame(0.0);

    runtime
  }

  pub(crate) fn key(&mut self, event: &KeyEvent, tx: &mut Tx) -> bool {
    if let Key::Command(c) = event.key {
      return self.shortcut(c, event.mods.shift, tx);
    }

    match (self.overlay, self.setting) {
      (Some(Overlay::Menu), _) => self.key_menu(event, tx),
      (Some(Overlay::Rename), _) => self.key_rename(event, tx),
      (Some(Overlay::Find) | None, Some(setting)) => {
        self.key_settings(event, setting, tx)
      }
      (Some(Overlay::Find), None) => self.key_find(event, tx),
      (None, None) => self.key_page(event),
    }
  }

  fn key_find(&mut self, event: &KeyEvent, tx: &mut Tx) -> bool {
    match event.key {
      Key::Enter if self.find.edit.focused => self.step(event.mods.shift, tx),
      Key::Escape => self.conclude(tx),
      _ => return false,
    }

    true
  }

  fn key_menu(&mut self, event: &KeyEvent, tx: &mut Tx) -> bool {
    match event.key {
      Key::Backspace if event.mods.cmd => self.discard(tx),
      Key::Down => {
        self.switcher.next();
        self.point(tx);
      }
      Key::Enter => self.choose(event.mods.shift, tx),
      Key::Escape => self.dismiss(tx),
      Key::Up => {
        self.switcher.previous();
        self.point(tx);
      }
      _ => return false,
    }

    true
  }

  fn key_page(&mut self, event: &KeyEvent) -> bool {
    if event.key != Key::Escape {
      return false;
    }

    if self.error.take().or_else(|| self.notice.take()).is_some() {
      self.warned = None;
      return true;
    }

    self
      .upgrade
      .take_if(|upgrade| matches!(upgrade, Upgrade::Ready(_)))
      .is_some()
  }

  fn key_rename(&mut self, event: &KeyEvent, tx: &mut Tx) -> bool {
    match event.key {
      Key::Enter => {
        if let Some(name) = self.switcher.name() {
          self.dismiss(tx);
          self.rename(&name);
        }
      }
      Key::Escape => self.dismiss(tx),
      _ => return false,
    }

    true
  }

  fn key_settings(
    &mut self,
    event: &KeyEvent,
    setting: Setting,
    tx: &mut Tx,
  ) -> bool {
    match event.key {
      Key::Down => self.setting = Some(setting.next()),
      Key::Enter if setting == Setting::Folder => self.browse(tx),
      Key::Escape => self.configure(tx),
      Key::Left => self.tune(setting, false),
      Key::Right => self.tune(setting, true),
      Key::Up => self.setting = Some(setting.previous()),
      _ => return false,
    }

    true
  }

  fn land(&mut self, seek: Option<String>, tx: &mut Tx) {
    let Some(text) = seek else {
      return;
    };

    self.find.edit.replace_text(text);

    self.find.search(&self.document.edit.text, 0);

    self.select();

    self.reveal(tx);
  }

  fn leave(&mut self, tx: &mut Tx) {
    let Some(name) = self.document.name().cloned() else {
      return;
    };

    self.places.insert(
      name.clone(),
      Place {
        anchor: self.document.edit.anchor,
        focus: self.document.edit.focus,
        scroll: None,
      },
    );

    tx.read_scroll_offset(Self::EDITOR, move |s: &mut Self, position, _| {
      if let (Some(place), Some(position)) = (s.places.get_mut(&name), position)
      {
        place.scroll = Some(position.offset[1]);
      }
    });
  }

  fn load(&mut self, name: Name) {
    self.disk.send(Request::Load {
      epoch: self.epoch,
      path: self.library.path(&name),
      name,
    });
  }

  fn loaded(
    &mut self,
    epoch: u64,
    modified: Option<SystemTime>,
    name: &Name,
    text: String,
    tx: &mut Tx,
  ) -> bool {
    if let Some(Opening { seek, .. }) =
      self.opening.take_if(|opening| opening.name == *name)
    {
      self.save();
      self.present(
        Document {
          modified,
          ..Document::new(Title::Given(name.clone()), text)
        },
        tx,
      );
      self.visit(name);
      self.land(seek, tx);

      return true;
    }

    if epoch != self.epoch
      || self.document.changes != Changes::Saved
      || self.document.name() != Some(name)
    {
      return false;
    }

    self.document.modified = modified;

    if self.document.edit.text == text {
      return false;
    }

    self.document.replace(text);
    self.recount();

    true
  }

  pub(crate) fn new(launch: Launch) -> Self {
    let Launch {
      document,
      error,
      library,
      settings,
      storage,
    } = launch;

    let mut state = Self {
      _directory: None,
      count: None,
      disk: Disk::new(),
      recent: document.name().cloned().into_iter().collect(),
      document,
      epoch: 0,
      error,
      find: Find::new(),
      grep: None,
      library,
      notice: None,
      now: Self::clock,
      opening: None,
      overlay: None,
      places: BTreeMap::new(),
      retry: 0.0,
      serial: 0,
      setting: None,
      settings,
      sought: 0,
      storage,
      switcher: Switcher::new(),
      unsaved: BTreeMap::new(),
      #[cfg(target_os = "macos")]
      update: None,
      upgrade: None,
      warned: None,
      watch: 0.0,
    };

    state.recount();

    state
  }

  fn open(&mut self, name: Name, seek: Option<String>, tx: &mut Tx) {
    let free = self.depart();

    if self.document.name() == Some(&name) {
      self.opening = None;
      self.land(seek, tx);
      return;
    }

    if !free {
      return;
    }

    self.opening = Some(Opening {
      name: name.clone(),
      seek,
    });

    self.load(name);
  }

  fn opened(&mut self, launch: Launch, tx: &mut Tx) {
    let Launch {
      document,
      error,
      library,
      settings: _,
      storage: _,
    } = launch;

    self.save();
    self.epoch += 1;
    self.error = error;
    self.library = library;
    self.recent = document.name().cloned().into_iter().collect();
    self.present(document, tx);
    self.places.clear();
    self.searched(tx);
  }

  fn persist(&mut self) {
    match &self.storage {
      Storage::Broken(error) => self.error = Some(error.clone()),
      Storage::File(path) => self.disk.send(Request::Configure {
        path: path.clone(),
        settings: self.settings.clone(),
      }),
      Storage::Memory => {}
    }
  }

  pub(crate) fn pick(&mut self, index: usize, tx: &mut Tx) {
    self.switcher.selected = index;
    self.choose(false, tx);
  }

  fn point(&self, tx: &mut Tx) {
    tx.scroll_into_view_in(
      Self::MENU,
      format!("switcher-entry-{}", self.switcher.selected),
    );
  }

  pub(crate) fn poll(&mut self, clock: f64, tx: &mut Tx) -> bool {
    let mut changed = false;

    while let Some(reply) = self.disk.next() {
      changed |= self.apply(reply, tx);
    }

    if clock >= self.retry && self.disk.idle() {
      self.resend();
    }

    if self.document.changes.due().is_some_and(|due| clock >= due) {
      changed |= self.save() || self.count.is_some();
    }

    if let Some(due) = self.grep
      && clock >= due
    {
      self.grep = None;

      changed |= self.save();

      if self.overlay == Some(Overlay::Menu)
        && let Some(text) = self.switcher.wanted()
      {
        self.disk.send(Request::Grep {
          root: self.library.root().into(),
          serial: self.sought,
          text: text.into(),
        });
      }
    }

    if clock >= self.watch {
      self.watch = clock + Self::WATCHING;

      if self.watch.is_finite() {
        tx.wake_at_key(Self::WATCH, self.watch);
      }

      if let Some(name) = self.document.name().cloned() {
        let path = self.library.path(&name);

        self.disk.send(Request::Check { name, path });
      }
    }

    changed
  }

  fn present(&mut self, mut document: Document, tx: &mut Tx) {
    self.leave(tx);

    let place = document
      .name()
      .and_then(|name| self.places.get(name))
      .copied()
      .filter(|place| {
        document.edit.text.is_char_boundary(place.anchor)
          && document.edit.text.is_char_boundary(place.focus)
      });

    if let Some(place) = place {
      document.attention = place.focus;
      document.edit.anchor = place.anchor;
      document.edit.focus = place.focus;
    }

    self.document = document;
    self.opening = None;
    self.notice = None;
    self.warned = None;
    self.recount();
    self.overlay = self.overlay.filter(|overlay| *overlay == Overlay::Menu);
    self.find.matches.clear();
    self.serial += 1;
    tx.instant();

    match self.overlay {
      Some(Overlay::Menu) => tx.focus("switcher-field", false),
      Some(Overlay::Find | Overlay::Rename) | None => {
        tx.focus(Self::EDITOR, false);
      }
    }

    if let Some(scroll) = place.and_then(|place| place.scroll) {
      tx.scroll_to_instant(Self::EDITOR, 0.0, scroll);
    }
  }

  pub(crate) fn quit(&mut self, tx: &mut Tx) {
    self.flush(tx);

    #[cfg(target_os = "macos")]
    if let Some(update) = &mut self.update {
      update.quit();
    }
  }

  pub(crate) fn quitting(&mut self, tx: &mut Tx) -> QuitResponse {
    self.flush(tx);

    if !self.stranded()
      || self.warned.replace(Leaving::App) == Some(Leaving::App)
    {
      QuitResponse::Quit
    } else {
      QuitResponse::Defer
    }
  }

  fn recount(&mut self) {
    self.count = self.settings.count.then(|| {
      self
        .document
        .edit
        .text
        .split_whitespace()
        .filter(|word| word.chars().any(char::is_alphanumeric))
        .count()
    });
  }

  fn refused(&mut self, save: Save, tx: &mut Tx) {
    let due = tx.clock() + Self::RETRY;

    if save.document != self.serial {
      self.unsaved.insert(save.document, save);
      self.retry = due;
      tx.wake_at_key(Self::RETRYING, due);
      return;
    }

    let Save { current, name, .. } = save;

    if self.document.name() != Some(&name) {
      return;
    }

    if self.warned != Some(Leaving::Page) && self.opening.take().is_some() {
      self.warned = Some(Leaving::Page);
    }

    self.document.changes = Changes::Refused(due);

    tx.wake_at_key(Self::SAVE, due);

    if let Some(current) = current
      && current != name
    {
      self.library.rename(&name, current.clone());
      self.recent.retain(|recent| *recent != name);
      self.visit(&current);
      self.document.title.rename(current);
    }
  }

  pub(crate) fn relocate(&mut self, root: Utf8PathBuf) {
    if !self.depart() {
      return;
    }

    self.settings.library = Some(root.clone());
    self.persist();
    self.disk.send(Request::Open { root });
  }

  fn rename(&mut self, name: &Name) {
    let Some(current) = self.document.name().cloned() else {
      return;
    };

    let name = self.library.free(name, Some(&current));

    if name == current {
      return;
    }

    self.document.changes = Changes::Saved;
    self.document.title = Title::Given(current.clone());

    self.store(Some(current), name);
  }

  fn resend(&mut self) {
    for save in mem::take(&mut self.unsaved).into_values() {
      self.disk.send(Request::Save(save));
    }
  }

  pub(crate) fn restart(&mut self, tx: &mut Tx) {
    self.flush(tx);

    if self.stranded() {
      return;
    }

    self.upgrade = self.upgrade.take().map(|upgrade| match upgrade {
      Upgrade::Ready(version) | Upgrade::Restarting(version) => {
        Upgrade::Restarting(version)
      }
    });

    #[cfg(target_os = "macos")]
    if let Some(update) = &mut self.update {
      update.restart();
    }
  }

  fn retitle(&mut self) {
    if let Some(name) = self.document.name() {
      self.overlay = Some(Overlay::Rename);
      self.switcher.rename(name);
    }
  }

  fn reveal(&mut self, tx: &mut Tx) {
    if let Some(found) = self.find.current() {
      self.document.attend(found.start);

      tx.scroll_center_unless_visible_in(
        format!("page-{}", self.serial),
        Find::CURRENT,
      );
    }
  }

  fn run(&mut self, command: Command, tx: &mut Tx) {
    match command {
      Command::Count => {
        self.adjust(Setting::Count, usize::from(!self.settings.count));
      }
      Command::Find => {
        self.setting = None;
        self.seek(tx);
      }
      Command::Focus => {
        self.adjust(Setting::Focus, usize::from(!self.settings.focus));
      }
      Command::New => {
        self.setting = None;
        self.fresh(tx);
      }
      Command::Rename => self.retitle(),
      Command::Settings => self.configure(tx),
      Command::Today => {
        self.setting = None;
        self.today(tx);
      }
    }
  }

  fn save(&mut self) -> bool {
    if mem::replace(&mut self.document.changes, Changes::Saved)
      == Changes::Saved
    {
      return false;
    }

    self.recount();

    let text = &self.document.edit.text;

    let current = self.document.name().cloned();

    let blank = text.trim().is_empty();

    let name = match &self.document.title {
      Title::Given(name) => name.clone(),
      Title::Derived(name) if blank => name.clone(),
      Title::Untitled if blank => return false,
      Title::Derived(_) | Title::Untitled => {
        self.library.free(&Name::titled(text), current.as_ref())
      }
    };

    self.store(current, name)
  }

  fn saved(
    &mut self,
    save: &Save,
    forked: bool,
    modified: Option<SystemTime>,
    saved: &Name,
  ) -> bool {
    let name = &save.name;

    let moved = saved != name;

    self.unsaved.remove(&save.document);

    self.warned = None;

    if save.document == self.serial {
      if moved {
        self.library.touch(saved, SystemTime::now());
      }

      if moved && self.document.name() == Some(name) {
        self.visit(saved);
        self.document.title.rename(saved.clone());
      }

      if self.document.name() == Some(saved) {
        self.document.modified = modified;
      }
    } else if moved {
      self.scan();
    }

    if forked {
      self.notice = Some(format!(
        "“{}” changed on disk, so this version is now “{}”",
        name.title(),
        saved.title(),
      ));
    }

    self.error.take().is_some() || moved
  }

  fn scan(&mut self) {
    self.disk.send(Request::Scan {
      epoch: self.epoch,
      root: self.library.root().into(),
    });
  }

  fn scanned(&mut self, library: Library) {
    self.library = library;

    if let Some(name) = self.document.name()
      && !self.library.contains(name)
    {
      self.library.touch(name, SystemTime::now());
    }

    for name in self.recent.iter().rev() {
      self.library.promote(name);
    }

    if self.overlay == Some(Overlay::Menu) {
      self.switcher.refresh(&self.library, self.document.name());
    }
  }

  pub(crate) fn searched(&mut self, tx: &mut Tx) {
    if self.overlay != Some(Overlay::Menu) {
      return;
    }

    self.switcher.search(&self.library, self.document.name());

    self.sought += 1;

    self.point(tx);

    self.grep = self.switcher.wanted().map(|_| {
      let due = tx.clock() + Self::TYPING;

      tx.wake_at_key(Self::GREP, due);

      due
    });
  }

  fn seed() -> io::Result<(TempDir, Utf8PathBuf)> {
    let directory = TempDir::new()?;

    let root = Utf8PathBuf::try_from(directory.path().to_path_buf())
      .map_err(FromPathBufError::into_io_error)?;

    let now = SystemTime::now();

    for (age, (name, text)) in scene::NOTES.iter().enumerate() {
      let path = root.join(name);

      if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
      }

      let mut file = File::create(path)?;

      file.write_all(text.as_bytes())?;

      file.set_modified(
        now - Duration::from_secs(60) * u32::try_from(age).unwrap_or_default(),
      )?;
    }

    Ok((directory, root))
  }

  fn seek(&mut self, tx: &mut Tx) {
    let edit = &self.document.edit;

    let from = edit.anchor.min(edit.focus);

    if let Some(selected) = edit.text.get(from..edit.anchor.max(edit.focus))
      && !selected.is_empty()
      && !selected.contains('\n')
    {
      self.find.edit.replace_text(selected);
    }

    self.find.edit.anchor = 0;
    self.find.edit.focus = self.find.edit.text.len();
    self.find.search(&edit.text, from);
    self.overlay = Some(Overlay::Find);

    tx.focus(Find::FIELD, false);

    self.reveal(tx);
  }

  fn select(&mut self) {
    if let Some(found) = self.find.current() {
      self.document.edit.anchor = found.start;
      self.document.edit.focus = found.end;
    }
  }

  pub(crate) fn settle(&mut self, tx: &mut Tx) {
    while let Some(reply) = self.disk.wait() {
      self.apply(reply, tx);
    }
  }

  pub(crate) fn setup(&mut self, waker: Waker) {
    self.disk.wake(waker);
  }

  fn shortcut(&mut self, key: char, shift: bool, tx: &mut Tx) -> bool {
    match key {
      ',' => self.run(Command::Settings, tx),
      'd' => self.run(Command::Focus, tx),
      'f' => self.run(Command::Find, tx),
      'g' | 'G' => self.step(shift, tx),
      'i' => self.run(Command::Count, tx),
      'k' | 'o' | 'p' => self.toggle(tx),
      'n' => self.run(Command::New, tx),
      'r' => self.run(Command::Rename, tx),
      's' => {
        self.save();
      }
      't' => self.run(Command::Today, tx),
      _ => return false,
    }

    true
  }

  pub(crate) fn show(&mut self) {
    self.overlay = Some(Overlay::Menu);

    self.scan();

    self.switcher.show(&self.library, self.document.name());
  }

  pub(crate) fn sought(&mut self, tx: &mut Tx) {
    let edit = &self.document.edit;

    self.find.search(&edit.text, edit.anchor.min(edit.focus));

    self.reveal(tx);
  }

  fn step(&mut self, back: bool, tx: &mut Tx) {
    if self.overlay == Some(Overlay::Find) {
      self.find.step(back);
    } else {
      let edit = &self.document.edit;

      if back {
        self.find.search(&edit.text, edit.anchor.min(edit.focus));
        self.find.step(true);
      } else {
        self.find.search(&edit.text, edit.anchor.max(edit.focus));
      }

      self.select();
    }

    self.reveal(tx);
  }

  fn store(&mut self, current: Option<Name>, name: Name) -> bool {
    let previous = current.as_ref().filter(|current| **current != name);

    let changed = current.is_none() || previous.is_some();

    if let Some(previous) = previous {
      self.places.remove(previous);
      self.library.rename(previous, name.clone());
      self.recent.retain(|recent| recent != previous);
    }

    self.library.touch(&name, SystemTime::now());

    self.visit(&name);

    self.epoch += 1;

    self.document.title.rename(name.clone());

    self.disk.send(Request::Save(Save {
      current,
      document: self.serial,
      modified: self.document.modified,
      name,
      root: self.library.root().into(),
      text: self.document.edit.text.clone(),
    }));

    changed
  }

  fn stranded(&self) -> bool {
    matches!(self.document.changes, Changes::Refused(_))
      || !self.unsaved.is_empty()
  }

  pub(crate) fn tally(&self) -> Option<String> {
    self
      .count
      .map(|count| format!("{count} word{}", if count == 1 { "" } else { "s" }))
  }

  fn today(&mut self, tx: &mut Tx) {
    let LocalTime {
      year, month, day, ..
    } = (self.now)();

    self.dismiss(tx);

    self.create(Name::titled(&format!("{year:04}-{month:02}-{day:02}")), tx);
  }

  fn toggle(&mut self, tx: &mut Tx) {
    match self.overlay {
      Some(Overlay::Menu | Overlay::Rename) => self.dismiss(tx),
      Some(Overlay::Find) | None => self.show(),
    }
  }

  fn tune(&mut self, setting: Setting, forward: bool) {
    let index = self.settings.chosen(setting);

    self.adjust(
      setting,
      if forward {
        index + 1
      } else {
        index.saturating_sub(1)
      },
    );
  }

  #[cfg(target_os = "macos")]
  pub(crate) fn updated(&mut self, tx: &mut Tx) {
    let Some(update) = &mut self.update else {
      return;
    };

    match update.poll() {
      None => {}
      Some(Err(error)) => {
        self.error = Some(format!("failed to update: {error}"));

        self.upgrade = self.upgrade.take().map(|upgrade| match upgrade {
          Upgrade::Ready(version) | Upgrade::Restarting(version) => {
            Upgrade::Ready(version)
          }
        });
      }
      Some(Ok(version)) => self.upgrade = Some(Upgrade::Ready(version)),
    }

    if update.leaving() {
      tx.quit();
    }
  }

  #[cfg(target_os = "macos")]
  pub(crate) fn updating(self, handle: AppHandle<Self>) -> Self {
    Self {
      update: Update::new(handle),
      ..self
    }
  }

  fn visit(&mut self, name: &Name) {
    self.recent.retain(|recent| recent != name);
    self.recent.insert(0, name.clone());
    self.library.promote(name);
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn note(name: &str) -> Entry {
    Entry::Note(name.parse().unwrap())
  }

  #[test]
  fn collision() {
    let mut app = TestApp::new(&[]);

    app
      .write("foo", "bar")
      .text("foo")
      .settle()
      .document(Some("foo 2"), "foo")
      .files(&[("foo", "bar"), ("foo 2", "foo")]);

    app.remove("foo");

    app
      .refocus()
      .settle()
      .write("foo", "bar")
      .key(Key::Enter)
      .text("baz")
      .settle()
      .document(Some("foo 2"), "foo\nbaz")
      .files(&[("foo", "bar"), ("foo 2", "foo\nbaz")]);

    TestApp::new(&[])
      .write("foo", "bar")
      .text("foo")
      .command('n')
      .settle()
      .document(None, "")
      .files(&[("foo", "bar"), ("foo 2", "foo")]);

    TestApp::new(&[])
      .write("foo", "bar")
      .text("foo")
      .command('s')
      .key(Key::Enter)
      .text("baz")
      .command('s')
      .settle()
      .document(Some("foo 2"), "foo\nbaz")
      .files(&[("foo", "bar"), ("foo 2", "foo\nbaz")]);
  }

  #[test]
  fn commanding() {
    TestApp::new(&[("foo", "bar"), ("baz", "")])
      .command('k')
      .shown("switcher")
      .entries(&[note("baz")])
      .commands(&Command::ALL)
      .text("fo mo")
      .entries(&[Entry::Create("fo mo".parse().unwrap())])
      .commands(&[Command::Focus])
      .key(Key::Enter)
      .absent("switcher")
      .absent("title")
      .command('k')
      .text("rename")
      .key(Key::Enter)
      .shown("switcher")
      .text("qux")
      .key(Key::Enter)
      .settle()
      .document(Some("qux"), "bar");
  }

  #[test]
  fn configuring() {
    let directory = TempDir::new().unwrap();

    let root = Utf8Path::from_path(directory.path()).unwrap();

    fs::write(root.join("baz.md"), "qux").unwrap();

    TestApp::new(&[("foo", "bar"), ("bob", "")])
      .command(',')
      .shown("settings")
      .absent(State::EDITOR)
      .key(Key::Down)
      .key(Key::Right)
      .key(Key::Down)
      .key(Key::Right)
      .key(Key::Right)
      .key(Key::Left)
      .settle()
      .settings(
        "appearance = \"system\"\ncount = false\nfocus = false\nfont = \
         \"serif\"\nsize = 18\nwidth = \"regular\"\n",
      )
      .key(Key::Escape)
      .absent("settings")
      .command('k')
      .command(',')
      .shown("settings")
      .absent("switcher")
      .key(Key::Escape)
      .rect(State::EDITOR, [130.0, 68.0, 620.0, 364.0])
      .command('k')
      .relocate(root)
      .settle()
      .entries(&[])
      .text("bar")
      .document(Some("baz"), "qux")
      .key(Key::Escape)
      .command('r')
      .relocate(root)
      .settle()
      .absent("switcher")
      .settings(&format!(
        "appearance = \"system\"\ncount = false\nfocus = false\nfont = \
         \"serif\"\nlibrary = \"{root}\"\nsize = 18\nwidth = \"regular\"\n",
      ));
  }

  #[test]
  fn counting() {
    TestApp::new(&[("foo", "# bar *baz*\n\n- bob"), ("qux", "a")])
      .absent("count")
      .command('i')
      .shown("count")
      .tally(Some("3 words"))
      .text(" a b")
      .tally(Some("3 words"))
      .settle()
      .tally(Some("5 words"))
      .command('p')
      .key(Key::Enter)
      .settle()
      .tally(Some("1 word"))
      .command('i')
      .absent("count")
      .tally(None);
  }

  #[test]
  fn creating() {
    let shift = Mods {
      shift: true,
      ..Mods::default()
    };

    TestApp::new(&[("foo", "bar")])
      .command('p')
      .text("baz/bob")
      .entries(&[Entry::Create("baz/bob".parse().unwrap())])
      .key(Key::Enter)
      .settle()
      .document(Some("baz/bob"), "")
      .text("qux")
      .command('p')
      .text("foo")
      .entries(&[note("foo")])
      .press(Key::Enter, shift)
      .settle()
      .document(Some("foo"), "bar")
      .files(&[("baz/bob", "qux"), ("foo", "bar")]);
  }

  #[test]
  fn dating() {
    TestApp::new(&[("foo", "bar")])
      .command(',')
      .command('t')
      .absent("settings")
      .settle()
      .document(Some("1970-01-01"), "")
      .text("baz")
      .command('p')
      .key(Key::Enter)
      .settle()
      .document(Some("foo"), "bar")
      .command('t')
      .settle()
      .document(Some("1970-01-01"), "baz")
      .files(&[("1970-01-01", "baz"), ("foo", "bar")]);
  }

  #[test]
  fn failing() {
    let mut app = TestApp::new(&[("foo", ""), ("bar", "")]);

    let path = app.remove("bar");

    app
      .command('p')
      .key(Key::Enter)
      .settle()
      .shown("error")
      .error(&format!(
        "failed to read note `{path}`: No such file or directory (os error 2)",
      ))
      .document(Some("foo"), "")
      .command('p')
      .entries(&[]);

    let mut app = TestApp::new(&[("foo", "")]);

    let root = app.ruin();

    let message = format!(
      "failed to create directory `{root}`: File exists (os error 17)",
    );

    app
      .command('p')
      .settle()
      .error(&message)
      .key(Key::Escape)
      .text("bar")
      .blur()
      .error(&message)
      .document(Some("foo"), "bar")
      .tick()
      .command('r')
      .text("baz")
      .key(Key::Enter)
      .settle()
      .error(&message)
      .document(Some("foo"), "bar");
  }

  #[test]
  fn finding() {
    let shift = Mods {
      shift: true,
      ..Mods::default()
    };

    TestApp::new(&[("foo", "bar baz Bar")])
      .command('f')
      .shown("find")
      .text("bar")
      .found("1 of 2")
      .key(Key::Enter)
      .found("2 of 2")
      .key(Key::Enter)
      .found("1 of 2")
      .press(Key::Enter, shift)
      .found("2 of 2")
      .key(Key::Escape)
      .absent("find")
      .selection(8..11)
      .text("qux")
      .document(Some("foo"), "bar baz qux")
      .command('g')
      .selection(0..3)
      .command('f')
      .found("1 of 1")
      .text("q")
      .found("1 of 1")
      .command('p')
      .absent("find");
  }

  #[test]
  fn flushing() {
    TestApp::new(&[])
      .text("foo")
      .blur()
      .files(&[("foo", "foo")])
      .text("bar")
      .quit()
      .files(&[("foobar", "foobar")]);
  }

  #[test]
  fn fresh() {
    TestApp::new(&[("foo", "bar")])
      .command('n')
      .document(None, "")
      .absent("title")
      .text("baz")
      .settle()
      .document(Some("baz"), "baz")
      .shown("title")
      .files(&[("baz", "baz"), ("foo", "bar")]);
  }

  #[test]
  fn naming() {
    TestApp::new(&[])
      .text("# foo")
      .settle()
      .files(&[("foo", "# foo")])
      .text(" bar")
      .key(Key::Enter)
      .text("baz")
      .settle()
      .document(Some("foo bar"), "# foo bar\nbaz")
      .files(&[("foo bar", "# foo bar\nbaz")]);

    TestApp::new(&[])
      .text("f")
      .settle()
      .key(Key::Backspace)
      .text("F")
      .settle()
      .document(Some("F"), "F")
      .files(&[("F", "F")]);
  }

  #[test]
  fn reloading() {
    TestApp::new(&[("foo", "bar")])
      .write("foo", "baz")
      .write("bob", "")
      .focus()
      .document(Some("foo"), "baz")
      .command('p')
      .entries(&[note("bob")])
      .key(Key::Escape)
      .refocus()
      .text("!")
      .command('s')
      .settle()
      .document(Some("foo"), "baz!")
      .refocus()
      .command('n')
      .settle()
      .document(None, "");
  }

  #[test]
  fn renaming() {
    TestApp::new(&[("foo", "bar"), ("baz", "")])
      .command('r')
      .shown("switcher")
      .entries(&[])
      .text("baz")
      .entries(&[])
      .key(Key::Enter)
      .settle()
      .absent("switcher")
      .document(Some("baz 2"), "bar")
      .files(&[("baz", ""), ("baz 2", "bar")])
      .text("!")
      .command('r')
      .text("qux/bob")
      .key(Key::Enter)
      .settle()
      .document(Some("qux/bob"), "bar!")
      .files(&[("baz", ""), ("qux/bob", "bar!")])
      .command('p')
      .entries(&[note("baz")])
      .key(Key::Escape)
      .command('r')
      .text("qux/Bob")
      .key(Key::Enter)
      .settle()
      .document(Some("qux/Bob"), "bar!")
      .files(&[("baz", ""), ("qux/Bob", "bar!")])
      .command('r')
      .key(Key::Right)
      .press(
        Key::Backspace,
        Mods {
          cmd: true,
          ..Mods::default()
        },
      )
      .text("bob")
      .key(Key::Enter)
      .settle()
      .document(Some("bob"), "bar!");
  }

  #[test]
  fn searching() {
    let entries = [
      Entry::Hit(Hit {
        line: "bob BAR bob".into(),
        name: "baz".parse().unwrap(),
      }),
      Entry::Create("bob".parse().unwrap()),
    ];

    TestApp::new(&[("foo", "bar"), ("baz", "qux\nbob BAR bob")])
      .command('k')
      .text("bob")
      .entries(&entries[1..])
      .settle()
      .entries(&entries)
      .key(Key::Enter)
      .settle()
      .absent("switcher")
      .document(Some("baz"), "qux\nbob BAR bob")
      .selection(4..7);
  }

  #[test]
  fn spotlight() {
    TestApp::new(&[("foo", "bar")])
      .shown("title")
      .command('d')
      .absent("title")
      .command('d')
      .shown("title");
  }

  #[test]
  fn stranding() {
    let mut app = TestApp::new(&[("foo", ""), ("bar", "")]);

    let root = app.ruin();

    let message =
      format!("failed to create directory `{root}`: File exists (os error 17)");

    app
      .text("baz")
      .command('p')
      .key(Key::Enter)
      .settle()
      .error(&message)
      .document(Some("foo"), "baz")
      .warned(Some(Leaving::Page))
      .text("!")
      .warned(None)
      .command('n')
      .document(Some("foo"), "baz!")
      .leave(QuitResponse::Defer)
      .warned(Some(Leaving::App))
      .command('n')
      .document(Some("foo"), "baz!")
      .command('n')
      .document(None, "")
      .settle()
      .error(&message)
      .leave(QuitResponse::Defer)
      .leave(QuitResponse::Quit)
      .error(&message)
      .mend()
      .settle()
      .files(&[("foo", "baz!")])
      .leave(QuitResponse::Quit);
  }

  #[test]
  fn storing() {
    TestApp::scene(|state| state.storage = Storage::Broken("foo".into()))
      .command('d')
      .error("foo")
      .command('d')
      .error("foo");
  }

  #[test]
  fn trashing() {
    let cmd = Mods {
      cmd: true,
      ..Mods::default()
    };

    TestApp::new(&[("foo", "bar"), ("baz", ""), ("bob", "")])
      .command('p')
      .press(Key::Backspace, cmd)
      .key(Key::Down)
      .press(Key::Backspace, cmd)
      .entries(&[note("baz"), note("bob")])
      .press(Key::Backspace, cmd)
      .settle()
      .entries(&[note("baz")])
      .files(&[("baz", ""), ("foo", "bar")])
      .text("foo")
      .entries(&[note("foo")])
      .press(Key::Backspace, cmd)
      .press(Key::Backspace, cmd)
      .settle()
      .shown("switcher")
      .document(Some("baz"), "")
      .files(&[("baz", "")])
      .trash(&[("bob", ""), ("foo", "bar")]);

    TestApp::new(&[("foo", ""), ("bar", "")])
      .command('p')
      .key(Key::Enter)
      .command('p')
      .press(Key::Backspace, cmd)
      .press(Key::Backspace, cmd)
      .settle()
      .document(Some("foo"), "")
      .files(&[("foo", "")])
      .trash(&[("bar", "")]);
  }

  #[test]
  fn upgrading() {
    TestApp::scene(|state| {
      state.upgrade = Some(Upgrade::Ready("1.2.3".into()));
    })
    .click("update-restart")
    .absent("update-restart")
    .shown("update");

    TestApp::scene(|state| {
      state.error = Some("foo".into());
      state.upgrade = Some(Upgrade::Ready("1.2.3".into()));
    })
    .shown("error")
    .key(Key::Escape)
    .absent("error")
    .shown("update")
    .key(Key::Escape)
    .absent("update");
  }

  #[test]
  fn watching() {
    TestApp::new(&[("foo", "bar")])
      .settle()
      .write("foo", "baz")
      .write("bob", "")
      .settle()
      .document(Some("foo"), "baz")
      .command('p')
      .settle()
      .entries(&[note("bob")])
      .key(Key::Escape)
      .text("!")
      .write("foo", "qux")
      .absent("notice")
      .settle()
      .shown("notice")
      .document(Some("foo 2"), "baz!")
      .files(&[("bob", ""), ("foo", "qux"), ("foo 2", "baz!")])
      .key(Key::Escape)
      .absent("notice")
      .text("!")
      .write("foo 2", "bar")
      .command('n')
      .settle()
      .shown("notice")
      .document(None, "")
      .files(&[
        ("bob", ""),
        ("foo", "qux"),
        ("foo 2", "bar"),
        ("foo 2 2", "baz!!"),
      ]);

    TestApp::new(&[("foo", "bar")])
      .write("foo", "baz")
      .command('r')
      .text("bob")
      .key(Key::Enter)
      .settle()
      .document(Some("bob"), "bar")
      .files(&[("bob", "bar"), ("foo", "baz")]);
  }

  #[test]
  fn switching() {
    TestApp::new(&[("foo", "foo text"), ("bar", "bar text"), ("baz", "")])
      .document(Some("foo"), "foo text")
      .absent("switcher")
      .command('p')
      .shown("switcher")
      .entries(&[note("bar"), note("baz")])
      .key(Key::Escape)
      .absent("switcher")
      .write("bob", "")
      .command('p')
      .key(Key::Down)
      .settle()
      .entries(&[note("bob"), note("bar"), note("baz")])
      .selected(2)
      .key(Key::Up)
      .key(Key::Enter)
      .settle()
      .absent("switcher")
      .document(Some("bar"), "bar text")
      .command('p')
      .entries(&[note("foo"), note("bob"), note("baz")])
      .key(Key::Enter)
      .settle()
      .document(Some("foo"), "foo text")
      .command('p')
      .text("bz")
      .entries(&[note("baz"), Entry::Create("bz".parse().unwrap())])
      .key(Key::Up)
      .key(Key::Down)
      .key(Key::Enter)
      .settle()
      .document(Some("baz"), "");
  }
}
