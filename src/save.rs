use super::*;

pub(crate) struct Save {
  pub(crate) current: Option<Name>,
  pub(crate) document: u64,
  pub(crate) modified: Option<SystemTime>,
  pub(crate) name: Name,
  pub(crate) root: Utf8PathBuf,
  pub(crate) text: String,
}

impl Save {
  pub(crate) fn run(self, home: &mut Option<Home>) -> Reply {
    let Self {
      current,
      document,
      modified,
      name,
      root,
      text,
    } = &self;

    let last = home.as_ref().filter(|home| home.document == *document);

    let stay = current.as_ref() == Some(name);

    let actual = current.as_ref().map(|current| {
      last
        .filter(|last| last.asked == *current)
        .map_or(current, |last| &last.saved)
    });

    let target = actual.filter(|_| stay).unwrap_or(name).clone();

    let path = root.join(target.path());

    let old = actual.map(|actual| root.join(actual.path())).filter(|old| {
      Library::modified(old).is_none_or(|found| {
        Some(found) == *modified
          || Some(found) == last.and_then(|last| last.modified)
      })
    });

    let forked = stay && old.is_none();

    let result = match old {
      Some(old) if stay => {
        Library::write(&old, text, Some(&old)).map(|()| target)
      }
      Some(old) if Library::same(&old, &path) => Library::recase(&old, &path)
        .and_then(|()| Library::write(&path, text, Some(&path)))
        .map(|()| target),
      Some(old) if old.exists() => {
        Library::place(root, &target, text, Some(&old)).and_then(|saved| {
          let path = root.join(saved.path());

          if path == old {
            return Ok(saved);
          }

          match Library::remove(&old) {
            Err(error) => {
              Library::remove(&path)?;
              Err(error)
            }
            Ok(()) => Ok(saved),
          }
        })
      }
      _ => Library::place(root, &target, text, None),
    };

    let modified = result
      .as_ref()
      .ok()
      .and_then(|saved| Library::modified(&root.join(saved.path())));

    if let Ok(saved) = &result {
      *home = Some(Home {
        asked: name.clone(),
        document: *document,
        modified,
        saved: saved.clone(),
      });
    }

    Reply::Saved {
      forked,
      modified,
      result,
      save: self,
    }
  }
}
