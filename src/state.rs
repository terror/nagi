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
  opening: Option<Opening>,
  pub(crate) path: Option<Utf8PathBuf>,
  places: BTreeMap<Name, Place>,
  pub(crate) recent: Vec<Name>,
  pub(crate) restarting: bool,
  pub(crate) serial: u64,
  pub(crate) setting: Option<Setting>,
  pub(crate) settings: Settings,
  sought: u64,
  pub(crate) switcher: Switcher,
  #[cfg(target_os = "macos")]
  pub(crate) update: Option<Update>,
  pub(crate) upgrade: Option<String>,
  watch: f64,
}

impl State {
  const DEBOUNCE: f64 = 0.5;
  pub(crate) const EDITOR: &str = "editor";
  const GREP: WakeKey = WakeKey::new(3);
  pub(crate) const MENU: &str = "switcher-list";
  pub(crate) const NAME: &str = "nagi";
  const RETRY: f64 = 2.0;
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
      Reply::Configured { result: Err(error) } => {
        self.fail(&error);
        true
      }
      Reply::Opened { launch } => {
        let Launch {
          document,
          error,
          library,
          modified,
          path: _,
          settings: _,
        } = launch;

        let (name, text) = match document {
          None => (None, String::new()),
          Some((name, text)) => (Some(name), text),
        };

        self.save();
        self.epoch += 1;
        self.error = error;
        self.library = library;
        self.recent = name.iter().cloned().collect();
        self.present(Document::new(name, text), tx);
        self.places.clear();
        self.document.modified = modified;

        true
      }
      Reply::Found {
        result: Ok(hits),
        serial,
      } => {
        if serial != self.sought || !self.switcher.open {
          return false;
        }

        self
          .switcher
          .found(hits, &self.library, self.document.name.as_ref());

        true
      }
      Reply::Checked { modified, name } => {
        if self.document.name.as_ref() == Some(&name)
          && self.document.modified != modified
        {
          if modified.is_none() {
            self.document.modified = None;
          } else if !self.document.dirty {
            self.load(name);
          }
        }

        false
      }
      Reply::Loaded {
        epoch,
        modified,
        name,
        result: Ok(text),
      } => {
        if let Some(Opening { seek, .. }) =
          self.opening.take_if(|opening| opening.name == name)
        {
          self.save();
          self.present(Document::new(Some(name.clone()), text), tx);
          self.document.modified = modified;
          self.visit(&name);
          self.land(seek, tx);

          return true;
        }

        if epoch != self.epoch
          || self.document.dirty
          || self.document.name.as_ref() != Some(&name)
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
      Reply::Saved {
        document,
        name,
        previous,
        result: Err(error),
        ..
      } => {
        if document == self.serial && self.document.name.as_ref() == Some(&name)
        {
          self.document.dirty = true;
          self.document.due = tx.clock() + Self::RETRY;

          tx.wake_at_key(Self::SAVE, self.document.due);

          if let Some(previous) = previous
            && previous != name
          {
            self.library.rename(&name, previous.clone());
            self.recent.retain(|recent| *recent != name);
            self.visit(&previous);
            self.document.name = Some(previous);
          }
        }

        self.fail(&error);

        true
      }
      Reply::Saved {
        document,
        forked,
        modified,
        name,
        result: Ok(saved),
        ..
      } => {
        let moved = saved != name;

        if moved {
          self.library.touch(&saved, SystemTime::now());
        }

        if document == self.serial {
          if moved && self.document.name.as_ref() == Some(&name) {
            self.visit(&saved);
            self.document.name = Some(saved.clone());
          }

          if self.document.name.as_ref() == Some(&saved) {
            self.document.modified = modified;
          }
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
      Reply::Scanned { epoch, .. } if epoch != self.epoch => {
        self.scan();
        false
      }
      Reply::Scanned {
        result: Err(error), ..
      } => {
        self.fail(&error);

        true
      }
      Reply::Scanned {
        result: Ok(library),
        ..
      } => {
        self.library = library;

        if let Some(name) = &self.document.name
          && !self.library.contains(name)
        {
          self.library.touch(name, SystemTime::now());
        }

        for name in self.recent.iter().rev() {
          self.library.promote(name);
        }

        if self.switcher.open {
          self
            .switcher
            .refresh(&self.library, self.document.name.as_ref());
        }

        true
      }
      Reply::Configured { result: Ok(()) }
      | Reply::Trashed { result: Ok(()) } => false,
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

  fn choose(&mut self, force: bool, tx: &mut Tx) {
    if self.switcher.renaming {
      if let Some(name) = self.switcher.name() {
        self.dismiss(tx);
        self.rename(&name);
      }

      return;
    }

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

  fn conclude(&mut self, tx: &mut Tx) {
    self.find.open = false;

    self.select();

    tx.focus(Self::EDITOR, false);
  }

  fn configure(&mut self, tx: &mut Tx) {
    self.setting = if self.setting.is_some() {
      tx.focus(Self::EDITOR, false);
      None
    } else {
      self.find.open = false;
      Some(Setting::ALL[0])
    };
  }

  fn create(&mut self, name: Name, tx: &mut Tx) {
    if self.library.contains(&name) {
      self.open(name, None, tx);
      return;
    }

    self.save();

    self.present(Document::new(Some(name.clone()), String::new()), tx);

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

  fn discard(&mut self, tx: &mut Tx) {
    let Some(Entry::Note(name)) =
      self.switcher.entries.get(self.switcher.selected).cloned()
    else {
      return;
    };

    if !mem::replace(&mut self.switcher.armed, true) {
      return;
    }

    let (document, name) = if self.document.name.as_ref() == Some(&name) {
      self.save();

      let document = self.serial;

      let name = self.document.name.clone().unwrap_or(name);

      self.present(Document::new(None, String::new()), tx);

      tx.focus("switcher-field", false);

      (Some(document), name)
    } else {
      (None, name)
    };

    self.library.forget(&name);

    self.opening.take_if(|opening| opening.name == name);

    self.places.remove(&name);

    self.epoch += 1;

    self.recent.retain(|recent| *recent != name);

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

    self
      .switcher
      .search(&self.library, self.document.name.as_ref());

    self.switcher.selected =
      selected.min(self.switcher.entries.len().saturating_sub(1));
  }

  pub(crate) fn dismiss(&mut self, tx: &mut Tx) {
    self.switcher.open = false;
    tx.focus(Self::EDITOR, false);
  }

  pub(crate) fn edited(&mut self, tx: &mut Tx) {
    let due = tx.clock() + Self::DEBOUNCE;

    self.document.edited(due);

    if self.find.open {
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

  pub(crate) fn focus(&mut self, focused: bool, _tx: &mut Tx) {
    if !focused {
      self.save();
      return;
    }

    self.scan();

    if !self.document.dirty
      && let Some(name) = self.document.name.clone()
    {
      self.load(name);
    }
  }

  fn fresh(&mut self, tx: &mut Tx) {
    self.save();

    self.dismiss(tx);

    if self.document.name.is_some() || !self.document.edit.text.is_empty() {
      self.present(Document::new(None, String::new()), tx);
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
    match &event.key {
      Key::Command(',') => self.run(Command::Settings, tx),
      Key::Command('d') => self.run(Command::Focus, tx),
      Key::Command('f') => self.run(Command::Find, tx),
      Key::Command('g' | 'G') => self.step(event.mods.shift, tx),
      Key::Backspace if self.switcher.open && event.mods.cmd => {
        self.discard(tx);
      }
      Key::Command('i') => self.run(Command::Count, tx),
      Key::Command('k' | 'o' | 'p') => self.toggle(tx),
      Key::Command('n') => self.run(Command::New, tx),
      Key::Command('r') => self.run(Command::Rename, tx),
      Key::Command('s') => {
        self.save();
      }
      Key::Down if self.switcher.open => {
        self.switcher.next();
        self.point(tx);
      }
      Key::Down if self.setting.is_some() => {
        self.setting = self.setting.map(Setting::next);
      }
      Key::Enter if self.switcher.open => self.choose(event.mods.shift, tx),
      Key::Enter if self.find.open && self.find.edit.focused => {
        self.step(event.mods.shift, tx);
      }
      Key::Enter if self.setting == Some(Setting::Folder) => self.browse(tx),
      Key::Escape if self.switcher.open => self.dismiss(tx),
      Key::Escape if self.setting.is_some() => self.configure(tx),
      Key::Escape if self.find.open => self.conclude(tx),
      Key::Escape if self.notice.is_some() => self.notice = None,
      Key::Escape if self.upgrade.is_some() && !self.restarting => {
        self.upgrade = None;
      }
      Key::Left if self.setting.is_some() && !self.switcher.open => {
        self.tune(false);
      }
      Key::Right if self.setting.is_some() && !self.switcher.open => {
        self.tune(true);
      }
      Key::Up if self.switcher.open => {
        self.switcher.previous();
        self.point(tx);
      }
      Key::Up if self.setting.is_some() => {
        self.setting = self.setting.map(Setting::previous);
      }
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
    let Some(name) = self.document.name.clone() else {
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

  pub(crate) fn new(launch: Launch) -> Self {
    let Launch {
      document,
      error,
      library,
      modified,
      path,
      settings,
    } = launch;

    let (name, text) = match document {
      None => (None, String::new()),
      Some((name, text)) => (Some(name), text),
    };

    let mut state = Self {
      _directory: None,
      count: None,
      disk: Disk::new(),
      recent: name.iter().cloned().collect(),
      document: Document::new(name, text),
      epoch: 0,
      error,
      find: Find::new(),
      grep: None,
      library,
      notice: None,
      opening: None,
      path,
      places: BTreeMap::new(),
      restarting: false,
      serial: 0,
      setting: None,
      settings,
      sought: 0,
      switcher: Switcher::new(),
      #[cfg(target_os = "macos")]
      update: None,
      upgrade: None,
      watch: 0.0,
    };

    state.document.modified = modified;

    state.recount();

    state
  }

  fn open(&mut self, name: Name, seek: Option<String>, tx: &mut Tx) {
    self.save();

    if self.document.name.as_ref() == Some(&name) {
      self.opening = None;
      self.land(seek, tx);
      return;
    }

    self.opening = Some(Opening {
      name: name.clone(),
      seek,
    });

    self.load(name);
  }

  fn persist(&mut self) {
    if let Some(path) = self.path.clone() {
      self.disk.send(Request::Configure {
        path,
        settings: self.settings.clone(),
      });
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

    if self.document.dirty && clock >= self.document.due {
      changed |= self.save() || self.count.is_some();
    }

    if let Some(due) = self.grep
      && clock >= due
    {
      self.grep = None;

      changed |= self.save();

      if let Some(text) = self.switcher.wanted() {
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

      if let Some(name) = self.document.name.clone() {
        let path = self.library.path(&name);

        self.disk.send(Request::Check { name, path });
      }
    }

    changed
  }

  fn present(&mut self, mut document: Document, tx: &mut Tx) {
    self.leave(tx);

    let place = document
      .name
      .as_ref()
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
    self.recount();
    self.find.open = false;
    self.find.matches.clear();
    self.serial += 1;
    tx.instant();
    tx.focus(Self::EDITOR, false);

    if let Some(scroll) = place.and_then(|place| place.scroll) {
      tx.scroll_to_instant(Self::EDITOR, 0.0, scroll);
    }
  }

  pub(crate) fn quit(&mut self, tx: &mut Tx) {
    self.save();
    self.settle(tx);

    #[cfg(target_os = "macos")]
    if let Some(update) = &mut self.update {
      update.quit();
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

  pub(crate) fn relocate(&mut self, root: Utf8PathBuf) {
    self.save();
    self.settings.library = Some(root.clone());
    self.persist();
    self.disk.send(Request::Open { root });
  }

  fn rename(&mut self, name: &Name) {
    let Some(current) = self.document.name.clone() else {
      return;
    };

    let name = self.library.free(name, Some(&current));

    if name == current {
      return;
    }

    self.document.dirty = false;
    self.document.provisional = false;

    self.store(Some(current), name);
  }

  pub(crate) fn restart(&mut self, _tx: &mut Tx) {
    self.save();

    self.restarting = true;

    #[cfg(target_os = "macos")]
    if let Some(update) = &mut self.update {
      update.restart();
    }
  }

  fn retitle(&mut self) {
    if let Some(name) = &self.document.name {
      self.find.open = false;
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
    }
  }

  fn save(&mut self) -> bool {
    if !mem::take(&mut self.document.dirty) {
      return false;
    }

    self.recount();

    let text = &self.document.edit.text;

    let current = self.document.name.clone();

    let titled = self.document.provisional && !text.trim().is_empty();

    let name = match (&current, titled) {
      (_, true) => self.library.free(&Name::titled(text), current.as_ref()),
      (Some(current), false) => current.clone(),
      (None, false) => return false,
    };

    self.store(current, name)
  }

  fn scan(&mut self) {
    self.disk.send(Request::Scan {
      epoch: self.epoch,
      root: self.library.root().into(),
    });
  }

  pub(crate) fn searched(&mut self, tx: &mut Tx) {
    self
      .switcher
      .search(&self.library, self.document.name.as_ref());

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

    let root =
      Utf8PathBuf::from_path_buf(directory.path().into()).map_err(|path| {
        io::Error::other(format!("`{}` is not valid unicode", path.display()))
      })?;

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
    self.find.open = true;
    self.find.search(&edit.text, from);
    self.switcher.open = false;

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

  pub(crate) fn show(&mut self) {
    self.find.open = false;

    self.scan();

    self
      .switcher
      .show(&self.library, self.document.name.as_ref());
  }

  pub(crate) fn sought(&mut self, tx: &mut Tx) {
    let edit = &self.document.edit;

    self.find.search(&edit.text, edit.anchor.min(edit.focus));

    self.reveal(tx);
  }

  fn step(&mut self, back: bool, tx: &mut Tx) {
    if self.find.open {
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

    self.document.name = Some(name.clone());

    self.disk.send(Request::Save {
      current,
      document: self.serial,
      modified: self.document.modified,
      name,
      root: self.library.root().into(),
      text: self.document.edit.text.clone(),
    });

    changed
  }

  pub(crate) fn tally(&self) -> Option<String> {
    self
      .count
      .map(|count| format!("{count} word{}", if count == 1 { "" } else { "s" }))
  }

  fn toggle(&mut self, tx: &mut Tx) {
    if self.switcher.open {
      self.dismiss(tx);
    } else {
      self.show();
    }
  }

  fn tune(&mut self, forward: bool) {
    let Some(setting) = self.setting else {
      return;
    };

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
        self.restarting = false;
      }
      Some(Ok(version)) => self.upgrade = Some(version),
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
    TestApp::new(&[])
      .write("foo", "bar")
      .text("foo")
      .settle()
      .document(Some("foo 2"), "foo")
      .files(&[("foo", "bar"), ("foo 2", "foo")]);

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

    TestApp::new(&[("foo", "bar")])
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
      .rect(State::EDITOR, [130.0, 68.0, 620.0, 364.0])
      .relocate(root)
      .settle()
      .document(Some("baz"), "qux")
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
      .files(&[("baz", ""), ("qux/Bob", "bar!")]);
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
    TestApp::scene(|state| state.upgrade = Some("1.2.3".into()))
      .click("update-restart")
      .absent("update-restart")
      .shown("update");

    TestApp::scene(|state| state.upgrade = Some("1.2.3".into()))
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
