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
  jump: Option<(Name, String)>,
  pub(crate) library: Library,
  pub(crate) notice: Option<String>,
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
  pub(crate) vim: Vim,
  watch: f64,
}

impl State {
  const DEBOUNCE: f64 = 0.5;
  pub(crate) const EDITOR: &str = "editor";
  const GREP: WakeKey = WakeKey::new(3);
  pub(crate) const MENU: &str = "switcher-list";
  pub(crate) const NAME: &str = "nagi";
  const SAVE: WakeKey = WakeKey::new(1);
  const TYPING: f64 = 0.15;
  const WATCH: WakeKey = WakeKey::new(2);
  const WATCHING: f64 = 2.0;

  pub(crate) fn adjust(&mut self, setting: Setting, index: usize) {
    self.setting = self.setting.map(|_| setting);
    self.settings.select(setting, index);

    if setting == Setting::Vim {
      self.vim.reset(&self.document.edit);
    }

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
            let path = self.library.path(&name);

            self.disk.send(Request::Load { name, path });
          }
        }

        false
      }
      Reply::Loaded {
        modified,
        name,
        result: Ok(text),
      } => {
        if self.document.name.as_ref() == Some(&name) {
          let changed = self.document.modified != modified;

          self.document.modified = modified;

          if self.document.edit.text == text {
            return false;
          }

          if self.document.dirty {
            if changed {
              self.fork(&name);
            }

            return changed;
          }

          self.document.replace(text);
          self.recount();
        } else {
          self.save();
          self.present(Document::new(Some(name.clone()), text), tx);
          self.document.modified = modified;
          self.visit(&name);
          self.land(tx);
        }

        true
      }
      Reply::Saved {
        name,
        result: Err(error),
        ..
      } => {
        if self.document.name.as_ref() != Some(&name) {
          self.fail(&error);
        } else if matches!(error, nagi_library::Error::Changed { .. }) {
          self.fork(&name);
        } else if matches!(error, nagi_library::Error::Exists { .. }) {
          self.document.dirty = true;
          self.document.name = None;

          if mem::replace(&mut self.document.provisional, true) {
            self.save();
          } else {
            self.fail(&error);
          }
        } else {
          self.document.dirty = true;
          self.fail(&error);
        }

        true
      }
      Reply::Saved {
        modified,
        name,
        result: Ok(()),
      } => {
        if self.document.name.as_ref() == Some(&name) {
          self.document.modified = modified;
        }

        self.error.take().is_some()
      }
      Reply::Found {
        result: Err(error), ..
      }
      | Reply::Loaded {
        result: Err(error), ..
      }
      | Reply::Scanned {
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
            .search(&self.library, self.document.name.as_ref());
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
        self.open(name.clone());
        self.jump = Some((name, text));
        self.land(tx);
      }
      Some(Entry::Note(name)) => self.open(name),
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
      self.open(name);
      return;
    }

    self.save();

    self.disk.send(Request::Save {
      name: name.clone(),
      path: self.library.path(&name),
      previous: None,
      replace: false,
      text: String::new(),
    });

    self.library.touch(&name, SystemTime::now());

    self.present(Document::new(Some(name.clone()), String::new()), tx);

    self.epoch += 1;

    self.visit(&name);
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

    let next = if self.document.name.as_ref() == Some(&name) {
      self.save();
      self.present(Document::new(None, String::new()), tx);
      tx.focus("switcher-field", false);
      true
    } else {
      false
    };

    self.library.forget(&name);

    self.places.remove(&name);

    self.epoch += 1;

    self.recent.retain(|recent| *recent != name);

    self.disk.send(Request::Trash {
      name,
      root: self.library.root().into(),
    });

    if next && let Some(note) = self.library.notes().first() {
      self.open(note.name.clone());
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
      let path = self.library.path(&name);

      self.disk.send(Request::Load { name, path });
    }
  }

  fn follow(&mut self, tx: &mut Tx) {
    self.document.attend(self.vim.cursor(&self.document.edit));

    tx.scroll_into_view_in(format!("page-{}", self.serial), Vim::CARET);
  }

  fn fork(&mut self, name: &Name) {
    let fork = self.library.free(name, None);

    self.notice = Some(format!(
      "“{}” changed on disk, so this version is now “{}”",
      name.title(),
      fork.title(),
    ));

    self.document.modified = None;
    self.document.provisional = false;

    self.store(None, fork);
  }

  fn fresh(&mut self, tx: &mut Tx) {
    self.save();

    self.dismiss(tx);

    if self.document.name.is_some() || !self.document.edit.text.is_empty() {
      self.present(Document::new(None, String::new()), tx);
    }
  }

  pub(crate) fn headless(self) -> Runtime<Self> {
    let mut runtime = Runtime::new(
      self,
      view::view,
      (880.0, 720.0),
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

  fn hunt(&mut self, back: bool, word: Option<Range<usize>>, tx: &mut Tx) {
    let edit = &self.document.edit;

    let cursor = self.vim.cursor(edit);

    let at = if let Some(word) = word {
      self.find.edit.replace_text(&edit.text[word.clone()]);
      word.start
    } else {
      cursor
    };

    if back {
      self.find.search(&edit.text, at);
      self.find.step(true);
    } else {
      self.find.search(&edit.text, edit.text.after(cursor));
    }

    self.select();

    self.reveal(tx);
  }

  pub(crate) fn key(&mut self, event: &KeyEvent, tx: &mut Tx) -> bool {
    if self.modal(event, tx) {
      return true;
    }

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
        if self.settings.vim && !event.mods.shift {
          self.conclude(tx);
        } else {
          self.step(event.mods.shift, tx);
        }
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
      _ => {
        if self.switcher.open
          || self.setting.is_some()
          || !self.document.edit.focused
          || !self.document.assist(event)
        {
          return false;
        }

        self.edited(tx);
      }
    }

    true
  }

  fn land(&mut self, tx: &mut Tx) {
    let document = &self.document;

    let Some((_, text)) = self
      .jump
      .take_if(|(name, _)| document.name.as_ref() == Some(name))
    else {
      return;
    };

    self.find.edit.replace_text(text.as_str());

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

  fn modal(&mut self, event: &KeyEvent, tx: &mut Tx) -> bool {
    if !self.settings.vim
      || self.switcher.open
      || self.setting.is_some()
      || !self.document.edit.focused
    {
      return false;
    }

    match self.vim.key(event, &mut self.document.edit) {
      Response::Edited => {
        self.edited(tx);
        self.follow(tx);
      }
      Response::Handled => self.follow(tx),
      Response::Hunt { back, word } => self.hunt(back, word, tx),
      Response::Ignored => return false,
      Response::Seek => self.seek(tx),
      Response::Travel { down } => Self::travel(down, tx),
    }

    true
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

    let document = Document::new(name.clone(), text);

    let mut state = Self {
      _directory: None,
      count: None,
      disk: Disk::new(),
      recent: name.iter().cloned().collect(),
      vim: Vim::new(&document.edit),
      document,
      epoch: 0,
      error,
      find: Find::new(),
      grep: None,
      jump: None,
      library,
      notice: None,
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

  fn open(&mut self, name: Name) {
    self.jump = None;

    self.save();

    if self.document.name.as_ref() == Some(&name) {
      return;
    }

    let path = self.library.path(&name);

    self.disk.send(Request::Load { name, path });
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
      changed |= self.save()
        || self.count.is_some()
        || !self.document.diagrams().is_empty();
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
      document.attend(place.focus);
    }

    self.vim.reset(&document.edit);
    self.document = document;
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

    self.library.rename(&current, name.clone());

    self.epoch += 1;
    self.recent.retain(|recent| *recent != current);
    self.visit(&name);

    self.document.dirty = false;
    self.document.name = Some(name.clone());
    self.document.provisional = false;

    self.disk.send(Request::Save {
      path: self.library.path(&name),
      previous: Some(self.library.path(&current)),
      name,
      replace: false,
      text: self.document.edit.text.clone(),
    });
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

    self.document.draw();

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
    let Some(found) = self.find.current() else {
      return;
    };

    if self.settings.vim {
      self.vim.jump(found.start, &mut self.document.edit);
    } else {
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
    } else if self.settings.vim {
      self.hunt(back, None, tx);
      return;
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
    let replace = current.as_ref() == Some(&name);

    let previous = current.filter(|current| *current != name);

    if let Some(previous) = &previous {
      self.places.remove(previous);
      self.library.rename(previous, name.clone());
      self.recent.retain(|recent| recent != previous);
    }

    self.library.touch(&name, SystemTime::now());

    self.visit(&name);

    self.epoch += 1;

    self.document.name = Some(name.clone());

    self.disk.send(Request::Save {
      path: self.library.path(&name),
      previous: previous.map(|previous| self.library.path(&previous)),
      name,
      replace,
      text: self.document.edit.text.clone(),
    });

    !replace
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

  fn travel(down: bool, tx: &mut Tx) {
    tx.read_layout(Vim::CARET, move |s: &mut Self, rect, tx| {
      let Some([x, y, _, height]) = rect else {
        s.vim.arrive(None, down, &mut s.document.edit);
        s.follow(tx);
        return;
      };

      let y = if down { y + height + 6.0 } else { y - 6.0 };

      tx.text_offset_at(
        Self::EDITOR,
        s.vim.goal(x),
        y,
        move |s: &mut Self, at, tx| {
          s.vim.arrive(at, down, &mut s.document.edit);
          s.follow(tx);
        },
      );
    });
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
         \"serif\"\nsize = 18\nvim = false\nwidth = \"regular\"\n",
      )
      .key(Key::Escape)
      .absent("settings")
      .rect(State::EDITOR, [130.0, 68.0, 620.0, 364.0])
      .relocate(root)
      .settle()
      .document(Some("baz"), "qux")
      .settings(&format!(
        "appearance = \"system\"\ncount = false\nfocus = false\nfont = \
         \"serif\"\nlibrary = \"{root}\"\nsize = 18\nvim = false\nwidth = \"regular\"\n",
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
  fn fencing() {
    let command = Mods {
      cmd: true,
      ..Mods::default()
    };

    let shift = Mods {
      shift: true,
      ..Mods::default()
    };

    TestApp::new(&[])
      .text("`")
      .text("`")
      .text("`")
      .document(None, "```\n```")
      .selection(3..3)
      .key(Key::Backspace)
      .document(None, "``")
      .text("`")
      .command('z')
      .document(None, "``")
      .text("`")
      .key(Key::Enter)
      .key(Key::Backspace)
      .document(None, "")
      .text("`")
      .text("`")
      .text("`")
      .text("foo")
      .key(Key::Enter)
      .text("  bar")
      .key(Key::Enter)
      .document(None, "```foo\n  bar\n  \n```")
      .key(Key::Tab)
      .document(None, "```foo\n  bar\n    \n```")
      .press(Key::Tab, shift)
      .document(None, "```foo\n  bar\n  \n```")
      .press(Key::Enter, command)
      .document(None, "```foo\n  bar\n  \n```\n")
      .selection(20..20)
      .text("baz")
      .key(Key::Left)
      .key(Key::Left)
      .press(Key::Right, shift)
      .press(Key::Right, shift)
      .text("`")
      .document(None, "```foo\n  bar\n  \n```\nb`az`")
      .selection(22..24);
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
  }

  #[test]
  fn reloading() {
    TestApp::new(&[("foo", "bar")])
      .write("foo", "baz")
      .write("bob", "")
      .focus()
      .document(Some("foo"), "baz")
      .command('p')
      .entries(&[note("bob")]);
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
      .entries(&[note("baz")]);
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
  fn vim() {
    let line = "foo ".repeat(40);

    TestApp::new(&[("foo", &line), ("bar", "baz\nfoo Foo")])
      .text("!")
      .command(',')
      .key(Key::Up)
      .key(Key::Right)
      .key(Key::Escape)
      .text("0")
      .shown(Vim::CARET)
      .selection(0..0)
      .text("j")
      .settle()
      .selection(88..88)
      .text("k")
      .settle()
      .selection(0..0)
      .text("$")
      .text("x")
      .document(Some("foo"), &line)
      .command('p')
      .key(Key::Enter)
      .settle()
      .text("g")
      .text("g")
      .text("/")
      .shown("find")
      .text("foo")
      .key(Key::Enter)
      .absent("find")
      .selection(4..4)
      .text("n")
      .selection(8..8)
      .text("N")
      .selection(4..4)
      .text("*")
      .selection(8..8)
      .text("c")
      .text("c")
      .absent(Vim::CARET)
      .text("qux")
      .key(Key::Escape)
      .shown(Vim::CARET)
      .document(Some("bar"), "baz\nqux")
      .settle()
      .files(&[("bar", "baz\nqux"), ("foo", &line)])
      .command('n')
      .text("a")
      .document(None, "a");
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
      .absent("notice");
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
      .command('p')
      .key(Key::Down)
      .key(Key::Up)
      .key(Key::Enter)
      .settle()
      .absent("switcher")
      .document(Some("bar"), "bar text")
      .command('p')
      .entries(&[note("foo"), note("baz")])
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
