use super::*;

pub struct Bench {
  _directory: TempDir,
  runtime: Runtime<State>,
  typed: bool,
}

impl Bench {
  const NOTE: &str = "foo.md";

  pub fn keystroke(&mut self) {
    let key = if self.typed {
      Key::Backspace
    } else {
      Key::Text("a".into())
    };

    self.typed = !self.typed;

    self.runtime.key(KeyEvent {
      key,
      mods: Mods::default(),
    });

    self.runtime.frame(1.0 / 60.0);
  }

  pub fn new(text: &str) -> io::Result<Self> {
    let directory = TempDir::new()?;

    fs::write(directory.path().join(Self::NOTE), text)?;

    let root =
      Utf8PathBuf::from_path_buf(directory.path().into()).map_err(|path| {
        io::Error::other(format!("`{}` is not valid unicode", path.display()))
      })?;

    Ok(Self {
      _directory: directory,
      runtime: State::new(Launch::new(root)).headless((880.0, 720.0)),
      typed: false,
    })
  }
}
