use super::*;

pub(crate) struct TestApp {
  _directory: Option<TempDir>,
  runtime: Runtime<State>,
  written: u64,
}

impl TestApp {
  const SETTINGS: &str = "settings.toml";
  const SIZE: (f32, f32) = (880.0, 720.0);

  #[track_caller]
  pub(crate) fn absent(&mut self, key: &str) -> &mut Self {
    assert_eq!(self.runtime.find(key), None, "`{key}` is shown");
    self
  }

  pub(crate) fn blur(&mut self) -> &mut Self {
    self.runtime.update(|s, tx| {
      s.focus(false, tx);
      s.settle(tx);
    });

    self.frame()
  }

  #[track_caller]
  pub(crate) fn caret(&mut self, expected: [f32; 4]) -> &mut Self {
    assert_eq!(self.runtime.ime_area(), Some(expected));
    self
  }

  #[track_caller]
  pub(crate) fn click(&mut self, key: &str) -> &mut Self {
    let [x, y, width, height] = self
      .runtime
      .elements()
      .into_iter()
      .find(|element| element.key.as_deref() == Some(key))
      .unwrap()
      .rect;

    let (x, y) = (x + width / 2.0, y + height / 2.0);

    self.runtime.pointer_move(x, y);
    self.runtime.pointer_down(x, y);
    self.runtime.pointer_up(x, y);

    self.frame()
  }

  pub(crate) fn command(&mut self, c: char) -> &mut Self {
    self.press(
      Key::Command(c),
      Mods {
        cmd: true,
        ..Mods::default()
      },
    )
  }

  #[track_caller]
  pub(crate) fn commands(&mut self, expected: &[Command]) -> &mut Self {
    let commands = self
      .runtime
      .state
      .switcher
      .entries
      .iter()
      .filter_map(|entry| match entry {
        Entry::Command(command) => Some(*command),
        Entry::Create(_) | Entry::Hit(_) | Entry::Note(_) => None,
      })
      .collect::<Vec<Command>>();

    assert_eq!(commands, expected);

    self
  }

  #[track_caller]
  pub(crate) fn document(
    &mut self,
    name: Option<&str>,
    text: &str,
  ) -> &mut Self {
    let document = &self.runtime.state.document;

    assert_eq!(
      (
        document.name().map(Name::as_str),
        document.edit.text.as_str(),
      ),
      (name, text),
    );

    self
  }

  #[track_caller]
  pub(crate) fn entries(&mut self, expected: &[Entry]) -> &mut Self {
    let entries = self
      .runtime
      .state
      .switcher
      .entries
      .iter()
      .filter(|entry| !matches!(entry, Entry::Command(_)))
      .cloned()
      .collect::<Vec<Entry>>();

    assert_eq!(entries, expected);

    self
  }

  #[track_caller]
  pub(crate) fn error(&mut self, expected: &str) -> &mut Self {
    assert_eq!(self.runtime.state.error.take().as_deref(), Some(expected));
    self.frame()
  }

  #[track_caller]
  pub(crate) fn files(&mut self, expected: &[(&str, &str)]) -> &mut Self {
    self.notes(self.root().to_owned(), expected)
  }

  pub(crate) fn focus(&mut self) -> &mut Self {
    self.refocus().settle()
  }

  #[track_caller]
  pub(crate) fn found(&mut self, expected: &str) -> &mut Self {
    assert_eq!(self.runtime.state.find.status(), expected);
    self
  }

  fn frame(&mut self) -> &mut Self {
    self.runtime.invalidate();
    self.runtime.frame(1.0 / 60.0);
    self
  }

  pub(crate) fn key(&mut self, key: Key) -> &mut Self {
    self.press(key, Mods::default())
  }

  #[track_caller]
  pub(crate) fn leave(&mut self, expected: QuitResponse) -> &mut Self {
    let mut response = None;

    self.runtime.update(|s, tx| response = Some(s.quitting(tx)));

    assert_eq!(response, Some(expected));

    self.frame()
  }

  pub(crate) fn mend(&mut self) -> &mut Self {
    fs::remove_file(self.root()).unwrap();
    fs::create_dir(self.root()).unwrap();
    self
  }

  pub(crate) fn new(notes: &[(&str, &str)]) -> Self {
    Self::sized(notes, Self::SIZE)
  }

  #[track_caller]
  fn notes(
    &mut self,
    root: Utf8PathBuf,
    expected: &[(&str, &str)],
  ) -> &mut Self {
    let library = Library::open(root).unwrap();

    let mut files = library
      .notes()
      .iter()
      .map(|note| {
        (
          note.name.to_string(),
          Library::read(&library.path(&note.name)).unwrap(),
        )
      })
      .collect::<Vec<(String, String)>>();

    files.sort();

    assert_eq!(
      files
        .iter()
        .map(|(name, text)| (name.as_str(), text.as_str()))
        .collect::<Vec<(&str, &str)>>(),
      expected,
    );

    self
  }

  pub(crate) fn press(&mut self, key: Key, mods: Mods) -> &mut Self {
    self.runtime.key(KeyEvent { key, mods });
    self.frame()
  }

  pub(crate) fn quit(&mut self) -> &mut Self {
    self.runtime.update(State::quit);
    self
  }

  #[track_caller]
  pub(crate) fn rect(&mut self, key: &str, expected: [f32; 4]) -> &mut Self {
    let element = self
      .runtime
      .elements()
      .into_iter()
      .find(|element| element.key.as_deref() == Some(key));

    assert_eq!(element.map(|element| element.rect), Some(expected));

    self
  }

  pub(crate) fn refocus(&mut self) -> &mut Self {
    self.runtime.update(|s, tx| s.focus(true, tx));
    self
  }

  pub(crate) fn relocate(&mut self, root: &Utf8Path) -> &mut Self {
    self.runtime.update(|s, _| s.relocate(root.into()));
    self.frame()
  }

  pub(crate) fn remove(&mut self, name: &str) -> Utf8PathBuf {
    let path = self.root().join(format!("{name}.md"));

    fs::remove_file(&path).unwrap();

    path
  }

  fn root(&self) -> &Utf8Path {
    self.runtime.state.library.root()
  }

  pub(crate) fn ruin(&mut self) -> Utf8PathBuf {
    let root = self.root().to_owned();

    fs::remove_dir_all(&root).unwrap();

    fs::write(&root, "").unwrap();

    root
  }

  pub(crate) fn scene(scene: fn(&mut State)) -> Self {
    let mut state = State::demo();

    scene(&mut state);

    Self {
      _directory: None,
      runtime: state.headless(Self::SIZE),
      written: 0,
    }
  }

  #[track_caller]
  pub(crate) fn scroll(&mut self, expected: f64) -> &mut Self {
    assert_eq!(
      self
        .runtime
        .scroll_offset_f64(State::EDITOR)
        .map(|(_, y)| y),
      Some(expected),
    );

    self
  }

  #[track_caller]
  pub(crate) fn selected(&mut self, expected: usize) -> &mut Self {
    assert_eq!(self.runtime.state.switcher.selected, expected);
    self
  }

  #[track_caller]
  pub(crate) fn selection(&mut self, expected: Range<usize>) -> &mut Self {
    let edit = &self.runtime.state.document.edit;

    assert_eq!(edit.anchor..edit.focus, expected);

    self
  }

  #[track_caller]
  pub(crate) fn settings(&mut self, expected: &str) -> &mut Self {
    let Storage::File(path) = &self.runtime.state.storage else {
      panic!("settings are not kept in a file");
    };

    assert_eq!(fs::read_to_string(path).unwrap(), expected);

    self
  }

  pub(crate) fn settle(&mut self) -> &mut Self {
    self.runtime.update(|s, tx| {
      s.poll(f64::INFINITY, tx);
      s.settle(tx);
    });

    self.frame()
  }

  #[track_caller]
  pub(crate) fn shown(&mut self, key: &str) -> &mut Self {
    assert_ne!(self.runtime.find(key), None, "`{key}` is not shown");
    self
  }

  pub(crate) fn sized(notes: &[(&str, &str)], size: (f32, f32)) -> Self {
    let directory = TempDir::new().unwrap();

    let root = Utf8Path::from_path(directory.path()).unwrap().to_owned();

    for (age, (name, text)) in notes.iter().enumerate() {
      let mut file = File::create(root.join(format!("{name}.md"))).unwrap();

      file.write_all(text.as_bytes()).unwrap();

      file
        .set_modified(
          SystemTime::UNIX_EPOCH
            + Duration::from_secs(u64::try_from(notes.len() - age).unwrap()),
        )
        .unwrap();
    }

    let mut state = State::new(Launch {
      storage: Storage::File(root.join(Self::SETTINGS)),
      ..Launch::new(root)
    });

    state.now = || LocalTime::at_offset(0, 0);

    Self {
      _directory: Some(directory),
      runtime: state.headless(size),
      written: 0,
    }
  }

  #[track_caller]
  pub(crate) fn tally(&mut self, expected: Option<&str>) -> &mut Self {
    assert_eq!(self.runtime.state.tally().as_deref(), expected);
    self
  }

  pub(crate) fn text(&mut self, text: &str) -> &mut Self {
    self.key(Key::Text(text.into()))
  }

  pub(crate) fn tick(&mut self) -> &mut Self {
    self.runtime.update(|s, tx| {
      s.poll(tx.clock(), tx);
      s.settle(tx);
    });

    self.frame()
  }

  #[track_caller]
  pub(crate) fn trash(&mut self, expected: &[(&str, &str)]) -> &mut Self {
    self.notes(self.root().join(Library::TRASH), expected)
  }

  #[track_caller]
  pub(crate) fn warned(&mut self, expected: Option<Leaving>) -> &mut Self {
    assert_eq!(self.runtime.state.warned, expected);
    self
  }

  pub(crate) fn wheel(&mut self, dy: f32) -> &mut Self {
    self.runtime.wheel(440.0, 360.0, dy);
    self.frame().frame()
  }

  #[track_caller]
  pub(crate) fn window(&mut self, expected: Range<usize>) -> &mut Self {
    assert_eq!(self.runtime.state.document.window(), expected);
    self
  }

  pub(crate) fn write(&mut self, name: &str, text: &str) -> &mut Self {
    self.written += 1;

    let mut file =
      File::create(self.root().join(format!("{name}.md"))).unwrap();

    file.write_all(text.as_bytes()).unwrap();

    file
      .set_modified(
        SystemTime::UNIX_EPOCH + Duration::from_secs(1 << 20 | self.written),
      )
      .unwrap();

    self
  }
}

impl Drop for TestApp {
  fn drop(&mut self) {
    if thread::panicking() {
      return;
    }

    assert_eq!(
      self.runtime.state.error, None,
      "the app showed an error the test did not name",
    );
  }
}
