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
  Save {
    current: Option<Name>,
    document: u64,
    modified: Option<SystemTime>,
    name: Name,
    root: Utf8PathBuf,
    text: String,
  },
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
      Self::Save {
        current,
        document,
        modified,
        name,
        root,
        text,
      } => {
        let last = home.as_ref().filter(|home| home.document == document);

        let stay = current.as_ref() == Some(&name);

        let actual = current.as_ref().map(|current| {
          last
            .filter(|last| last.asked == *current)
            .map_or(current, |last| &last.saved)
        });

        let target = actual.filter(|_| stay).unwrap_or(&name).clone();

        let path = root.join(target.path());

        let old = actual.map(|actual| root.join(actual.path())).filter(|old| {
          Library::modified(old).is_none_or(|found| {
            Some(found) == modified
              || Some(found) == last.and_then(|last| last.modified)
          })
        });

        let forked = stay && old.is_none();

        let result = match old {
          Some(old) if stay => {
            Library::write(&old, &text, Some(&old)).map(|()| target)
          }
          Some(old) if Library::same(&old, &path) => {
            Library::recase(&old, &path)
              .and_then(|()| Library::write(&path, &text, Some(&path)))
              .map(|()| target)
          }
          Some(old) if old.exists() => {
            Library::place(&root, &target, &text, Some(&old)).and_then(
              |saved| {
                if root.join(saved.path()) == old {
                  return Ok(saved);
                }

                Library::remove(&old).map(|()| saved)
              },
            )
          }
          _ => Library::place(&root, &target, &text, None),
        };

        let modified = result
          .as_ref()
          .ok()
          .and_then(|saved| Library::modified(&root.join(saved.path())));

        if let Ok(saved) = &result {
          *home = Some(Home {
            asked: name.clone(),
            document,
            modified,
            saved: saved.clone(),
          });
        }

        Reply::Saved {
          document,
          forked,
          modified,
          name,
          previous: current,
          result,
        }
      }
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
