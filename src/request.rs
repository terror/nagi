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
    modified: Option<SystemTime>,
    name: Name,
    previous: Option<Name>,
    replace: bool,
    root: Utf8PathBuf,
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
    written: &mut BTreeMap<Utf8PathBuf, SystemTime>,
  ) -> Reply {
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
        modified,
        name,
        previous,
        replace,
        root,
        text,
      } => {
        let path = root.join(name.path());

        let superseded =
          previous.as_ref().map(|previous| root.join(previous.path()));

        let foreign = |path: &Utf8Path| {
          Library::modified(path).is_some_and(|found| {
            Some(found) != modified && Some(&found) != written.get(path)
          })
        };

        let forked = replace && foreign(&path);

        let superseded = superseded.filter(|previous| !foreign(previous));

        let result = match superseded {
          None if replace && !forked => {
            Library::write(&path, &text, true).map(|()| name.clone())
          }
          Some(previous) if Library::same(&previous, &path) => {
            Library::recase(&previous, &path)
              .and_then(|()| Library::write(&path, &text, true))
              .map(|()| name.clone())
          }
          superseded => Library::place(&root, &name, &text).and_then(|saved| {
            superseded
              .map_or(Ok(()), |previous| Library::remove(&previous))
              .map(|()| saved)
          }),
        };

        let modified = result.as_ref().ok().and_then(|saved| {
          let path = root.join(saved.path());

          let modified = Library::modified(&path)?;

          written.insert(path, modified);

          Some(modified)
        });

        Reply::Saved {
          forked,
          modified,
          name,
          previous,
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
