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
  pub(crate) fn run(
    self,
    seen: &mut BTreeMap<Utf8PathBuf, Option<SystemTime>>,
  ) -> Reply {
    match self {
      Self::Check { name, path } => {
        let modified = Library::modified(&path);

        seen.entry(path).or_insert(modified);

        Reply::Checked { modified, name }
      }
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

        let modified = Library::modified(&path);

        seen.insert(path, modified);

        Reply::Loaded {
          modified,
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
        let unchanged = match seen.get(&path) {
          Some(known) if replace => Library::unchanged(&path, *known),
          _ => Ok(()),
        };

        let result = unchanged
          .and_then(|()| Library::write(&path, &text, replace))
          .and_then(|()| match &previous {
            None => Ok(()),
            Some(previous) => Library::remove(previous),
          });

        let modified = Library::modified(&path);

        if result.is_ok() {
          if let Some(previous) = &previous {
            seen.remove(previous);
          }

          seen.insert(path, modified);
        }

        Reply::Saved {
          modified,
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
