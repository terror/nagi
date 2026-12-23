use super::*;

pub(crate) enum Request {
  Check {
    name: Name,
    path: Utf8PathBuf,
  },
  Configure {
    path: Utf8PathBuf,
    settings: Settings,
  },
  Grep {
    root: Utf8PathBuf,
    serial: u64,
    text: String,
  },
  Load {
    name: Name,
    path: Utf8PathBuf,
  },
  Open {
    root: Utf8PathBuf,
  },
  Save {
    name: Name,
    path: Utf8PathBuf,
    previous: Option<Utf8PathBuf>,
    replace: bool,
    text: String,
  },
  Scan {
    epoch: u64,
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
      Self::Check { name, path } => Reply::Checked {
        modified: Library::modified(&path),
        name,
      },
      Self::Configure { path, settings } => Reply::Configured {
        result: settings.save(&path),
      },
      Self::Grep { root, serial, text } => Reply::Found {
        result: Library::open(root)
          .map(|library| library.grep(&text, Switcher::HITS)),
        serial,
      },
      Self::Load { name, path } => {
        let result = Library::read(&path);

        Reply::Loaded {
          modified: Library::modified(&path),
          name,
          result,
        }
      }
      Self::Open { root } => Reply::Opened {
        launch: Launch::new(root),
      },
      Self::Save {
        name,
        path,
        previous,
        replace,
        text,
      } => {
        let result =
          Library::write(&path, &text, replace).and_then(|()| match previous {
            None => Ok(()),
            Some(previous) => Library::remove(&previous),
          });

        Reply::Saved {
          modified: Library::modified(&path),
          name,
          result,
        }
      }
      Self::Scan { epoch, root } => Reply::Scanned {
        epoch,
        result: Library::open(root),
      },
      Self::Trash { name, root } => Reply::Trashed {
        result: Library::trash(&root, &name),
      },
    }
  }
}
