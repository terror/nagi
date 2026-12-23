use super::*;

pub(crate) enum Request {
  Load {
    name: Name,
    path: Utf8PathBuf,
  },
  Save {
    name: Name,
    path: Utf8PathBuf,
    previous: Option<Utf8PathBuf>,
    replace: bool,
    text: String,
  },
  Scan {
    root: Utf8PathBuf,
  },
  Trash {
    name: Name,
    root: Utf8PathBuf,
  },
}

impl Request {
  pub(crate) fn run(self) -> Reply {
    match self {
      Self::Load { name, path } => Reply::Loaded {
        name,
        result: Library::read(&path),
      },
      Self::Save {
        name,
        path,
        previous,
        replace,
        text,
      } => Reply::Saved {
        name,
        result: Library::write(&path, &text, replace).and_then(|()| {
          match previous {
            None => Ok(()),
            Some(previous) => Library::remove(&previous),
          }
        }),
      },
      Self::Scan { root } => Reply::Scanned {
        result: Library::open(root),
      },
      Self::Trash { name, root } => Reply::Trashed {
        result: Library::trash(&root, &name),
      },
    }
  }
}
