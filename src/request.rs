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
    epoch: u64,
    name: Name,
    path: Utf8PathBuf,
  },
  Open {
    root: Utf8PathBuf,
  },
  Save(Save),
  Scan {
    epoch: u64,
    root: Utf8PathBuf,
  },
  Trash {
    document: Option<u64>,
    name: Name,
    root: Utf8PathBuf,
  },
}

impl Request {
  pub(crate) fn run(self, home: &mut Option<Home>) -> Reply {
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
      Self::Load { epoch, name, path } => Reply::Loaded {
        epoch,
        modified: Library::modified(&path),
        name,
        result: Library::read(&path),
      },
      Self::Open { root } => Reply::Opened {
        launch: Launch::new(root),
      },
      Self::Save(save) => save.run(home),
      Self::Scan { epoch, root } => Reply::Scanned {
        epoch,
        result: Library::open(root),
      },
      Self::Trash {
        document,
        name,
        root,
      } => {
        let name = home
          .take_if(|home| Some(home.document) == document && home.asked == name)
          .map_or(name, |home| home.saved);

        Reply::Trashed {
          result: Library::trash(&root, &name),
        }
      }
    }
  }
}
