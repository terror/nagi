use super::*;

pub(crate) struct Launch {
  pub(crate) document: Option<(Name, String)>,
  pub(crate) error: Option<String>,
  pub(crate) library: Library,
  pub(crate) modified: Option<SystemTime>,
  pub(crate) path: Option<Utf8PathBuf>,
  pub(crate) settings: Settings,
}

impl Launch {
  pub(crate) fn configured(
    library: Option<Utf8PathBuf>,
    fallback: Utf8PathBuf,
    path: Utf8PathBuf,
  ) -> Self {
    let (settings, error) = match Settings::load(&path) {
      Err(error) => (Settings::default(), Some(Report(&error).to_string())),
      Ok(settings) => (settings, None),
    };

    let launch = Self::new(
      library
        .or_else(|| settings.library.clone())
        .unwrap_or(fallback),
    );

    let path = error.is_none().then_some(path);

    Self {
      error: error.or(launch.error),
      path,
      settings,
      ..launch
    }
  }

  pub(crate) fn new(root: Utf8PathBuf) -> Self {
    let library = match Library::open(&root) {
      Err(error) => {
        return Self {
          error: Some(Report(&error).to_string()),
          ..Self::of(Library::new(root))
        };
      }
      Ok(library) => library,
    };

    let Some(name) = library.notes().first().map(|note| note.name.clone())
    else {
      return Self::of(library);
    };

    let path = library.path(&name);

    let modified = Library::modified(&path);

    match Library::read(&path) {
      Err(error) => Self {
        error: Some(Report(&error).to_string()),
        ..Self::of(library)
      },
      Ok(text) => Self {
        document: Some((name, text)),
        modified,
        ..Self::of(library)
      },
    }
  }

  pub(crate) fn of(library: Library) -> Self {
    Self {
      document: None,
      error: None,
      library,
      modified: None,
      path: None,
      settings: Settings::default(),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn configured() {
    #[track_caller]
    fn case(library: Option<&Utf8Path>, root: &Utf8Path, expected: &str) {
      let launch = Launch::configured(
        library.map(Into::into),
        root.join("baz"),
        root.join("foo"),
      );

      assert_eq!(launch.library.root(), root.join(expected));
      assert_eq!(launch.path, Some(root.join("foo")));
      assert_eq!(u8::from(launch.settings.size), 18);
    }

    let directory = TempDir::new().unwrap();

    let root = Utf8Path::from_path(directory.path()).unwrap();

    let path = root.join("foo");

    fs::write(&path, format!("library = \"{root}/bar\"\nsize = 18\n")).unwrap();

    case(None, root, "bar");
    case(Some(&root.join("qux")), root, "qux");
  }
}
