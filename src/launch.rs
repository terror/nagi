use super::*;

pub(crate) struct Launch {
  pub(crate) document: Option<(Name, String)>,
  pub(crate) error: Option<String>,
  pub(crate) library: Library,
}

impl Launch {
  pub(crate) fn new(root: Utf8PathBuf) -> Self {
    let library = match Library::open(&root) {
      Err(error) => {
        return Self {
          document: None,
          error: Some(Report(&error).to_string()),
          library: Library::new(root),
        };
      }
      Ok(library) => library,
    };

    let Some(name) = library.notes().first().map(|note| note.name.clone())
    else {
      return Self {
        document: None,
        error: None,
        library,
      };
    };

    match Library::read(&library.path(&name)) {
      Err(error) => Self {
        document: None,
        error: Some(Report(&error).to_string()),
        library,
      },
      Ok(text) => Self {
        document: Some((name, text)),
        error: None,
        library,
      },
    }
  }
}
