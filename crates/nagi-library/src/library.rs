use super::*;

#[cfg(target_os = "macos")]
use std::os::darwin::fs::MetadataExt;

#[cfg(unix)]
use std::{fs::Permissions, os::unix::fs::PermissionsExt};

#[derive(Debug)]
pub struct Library {
  notes: Vec<Note>,
  root: Utf8PathBuf,
}

impl Library {
  const LEAD: usize = 24;
  pub const TRASH: &str = ".trash";

  fn candidates(name: &Name) -> impl Iterator<Item = Name> {
    iter::once(name.clone()).chain((2..).map(|number| name.numbered(number)))
  }

  pub fn contains(&self, name: &Name) -> bool {
    self.notes.iter().any(|note| note.name == *name)
  }

  fn copy(from: &Utf8Path, to: &Utf8Path) -> io::Result<File> {
    fs::copy(from, to)?;

    Self::unlock(to)?;

    File::options().write(true).truncate(true).open(to)
  }

  fn draft(path: &Utf8Path, old: Option<&Utf8Path>) -> io::Result<File> {
    fs::remove_file(path).ok();

    old.filter(|old| !Self::locked(old)).map_or_else(
      || File::create(path),
      |old| {
        Self::copy(old, path).or_else(|_| {
          fs::remove_file(path).ok();
          File::create(path)
        })
      },
    )
  }

  pub fn forget(&mut self, name: &Name) {
    self.notes.retain(|note| note.name != *name);
  }

  pub fn free(&self, name: &Name, current: Option<&Name>) -> Name {
    let free = |candidate: &Name| {
      current == Some(candidate) || !self.contains(candidate)
    };

    if free(name) {
      return name.clone();
    }

    (2..self.notes.len() + 3)
      .map(|number| name.numbered(number))
      .find(free)
      .unwrap()
  }

  pub fn grep(&self, text: &str, limit: usize) -> Vec<Hit> {
    let needle = Needle::new(text);

    self
      .notes
      .iter()
      .filter_map(|note| {
        let content = Self::read(&self.path(&note.name)).ok()?;

        let at = needle.find(&content, 0)?.start;

        let start = content[..at].rfind('\n').map_or(0, |end| end + 1);

        let end = content[at..]
          .find('\n')
          .map_or(content.len(), |end| at + end);

        let lead = content[start..at]
          .char_indices()
          .rev()
          .nth(Self::LEAD - 1)
          .map(|(index, _)| start + index)
          .filter(|lead| *lead > start);

        let line = match lead {
          None => content[start..end].trim().into(),
          Some(lead) => format!("…{}", content[lead..end].trim_end()),
        };

        Some(Hit {
          line,
          name: note.name.clone(),
        })
      })
      .take(limit)
      .collect()
  }

  pub fn modified(path: &Utf8Path) -> Option<SystemTime> {
    fs::metadata(path)
      .and_then(|metadata| metadata.modified())
      .ok()
  }

  pub fn new(root: impl Into<Utf8PathBuf>) -> Self {
    Self {
      notes: Vec::new(),
      root: root.into(),
    }
  }

  pub fn notes(&self) -> &[Note] {
    &self.notes
  }

  pub fn open(root: impl Into<Utf8PathBuf>) -> Result<Self> {
    let root = root.into();

    fs::create_dir_all(&root)
      .context(error::DirectoryCreate { path: &root })?;

    let mut notes = Vec::new();

    Self::scan(&root, Utf8Path::new(""), &mut notes)?;

    notes.sort_by(|a, b| {
      (Reverse(a.modified), &a.name).cmp(&(Reverse(b.modified), &b.name))
    });

    Ok(Self { notes, root })
  }

  pub fn path(&self, name: &Name) -> Utf8PathBuf {
    self.root.join(name.path())
  }

  pub fn place(
    root: &Utf8Path,
    name: &Name,
    text: &str,
    old: Option<&Utf8Path>,
  ) -> Result<Name> {
    Self::candidates(name)
      .map(|name| {
        Self::write(&root.join(name.path()), text, old).map(|()| name)
      })
      .find(|result| !matches!(result, Err(Error::Exists { .. })))
      .unwrap()
  }

  pub fn promote(&mut self, name: &Name) {
    if let Some(index) = self.notes.iter().position(|note| note.name == *name) {
      self.notes[..=index].rotate_right(1);
    }
  }

  pub fn read(path: &Utf8Path) -> Result<String> {
    fs::read_to_string(path).context(error::NoteRead { path })
  }

  pub fn recase(from: &Utf8Path, to: &Utf8Path) -> Result {
    fs::rename(from, to).context(error::NoteWrite { path: to })
  }

  pub fn remove(path: &Utf8Path) -> Result {
    fs::remove_file(path).context(error::NoteRemove { path })
  }

  pub fn rename(&mut self, from: &Name, to: Name) {
    if let Some(note) = self.notes.iter_mut().find(|note| note.name == *from) {
      note.name = to;
    }
  }

  pub fn root(&self) -> &Utf8Path {
    &self.root
  }

  pub fn same(a: &Utf8Path, b: &Utf8Path) -> bool {
    matches!(
      (a.canonicalize_utf8(), b.canonicalize_utf8()),
      (Ok(a), Ok(b)) if a == b
    )
  }

  fn scan(root: &Utf8Path, folder: &Utf8Path, notes: &mut Vec<Note>) -> Result {
    let directory = root.join(folder);

    let context = error::DirectoryRead { path: &directory };

    for entry in fs::read_dir(&directory).context(context)? {
      let entry = entry.context(context)?;

      let Ok(file_name) = entry.file_name().into_string() else {
        continue;
      };

      if file_name.starts_with('.') {
        continue;
      }

      let path = folder.join(file_name);

      let kind = entry.file_type().context(context)?;

      if kind.is_dir() {
        Self::scan(root, &path, notes)?;
      } else if kind.is_file()
        && let Some(name) = Name::from_path(&path)
      {
        notes.push(Note {
          modified: entry
            .metadata()
            .and_then(|metadata| metadata.modified())
            .context(context)?,
          name,
        });
      }
    }

    Ok(())
  }

  pub fn search(&self, query: &Query) -> Vec<&Note> {
    let mut matches = self
      .notes
      .iter()
      .filter_map(|note| {
        query
          .score(note.name.title())
          .map(|score| score * 2)
          .or_else(|| query.score(note.name.as_str()))
          .map(|score| (score, note))
      })
      .collect::<Vec<(u32, &Note)>>();

    matches.sort_by_key(|(score, _)| Reverse(*score));

    matches.into_iter().map(|(_, note)| note).collect()
  }

  pub fn touch(&mut self, name: &Name, modified: SystemTime) {
    self.notes.retain(|note| note.name != *name);

    self.notes.insert(
      0,
      Note {
        modified,
        name: name.clone(),
      },
    );
  }

  pub fn trash(root: &Utf8Path, name: &Name) -> Result {
    let path = root.join(name.path());

    let context = error::NoteTrash { path: &path };

    let trash = root.join(Self::TRASH);

    let destination = Self::candidates(name)
      .map(|name| trash.join(name.path()))
      .find(|destination| !destination.exists())
      .unwrap();

    if let Some(parent) = destination.parent() {
      fs::create_dir_all(parent).context(context)?;
    }

    fs::rename(&path, destination).context(context)
  }

  pub fn write(path: &Utf8Path, text: &str, old: Option<&Utf8Path>) -> Result {
    let directory = path.parent().unwrap_or(Utf8Path::new("."));

    fs::create_dir_all(directory)
      .context(error::DirectoryCreate { path: directory })?;

    let temporary =
      directory.join(format!(".{}.nagi", path.file_name().unwrap_or_default()));

    let context = error::NoteWrite { path };

    let written = Self::draft(&temporary, old).and_then(|mut file| {
      file.write_all(text.as_bytes())?;
      file.sync_all()
    });

    let placed = written.and_then(|()| {
      if let Some(Ok(metadata)) = old.map(fs::metadata) {
        fs::set_permissions(&temporary, metadata.permissions())?;
      }

      if old == Some(path) {
        fs::rename(&temporary, path)
      } else {
        match fs::hard_link(&temporary, path) {
          Err(source) if source.kind() != io::ErrorKind::AlreadyExists => {
            File::create_new(path)?;

            fs::rename(&temporary, path).inspect_err(|_| {
              fs::remove_file(path).ok();
            })
          }
          Err(source) => Err(source),
          Ok(()) => fs::remove_file(&temporary),
        }
      }
    });

    match placed {
      Err(source) => {
        let removed = fs::remove_file(&temporary);

        if source.kind() == io::ErrorKind::AlreadyExists && removed.is_ok() {
          return error::Exists { path }.fail();
        }

        Err(source).context(context)
      }
      Ok(()) => Self::sync(directory).context(context),
    }
  }
}

#[cfg(target_os = "macos")]
impl Library {
  const LOCKED: u32 = 0x2;

  fn locked(path: &Utf8Path) -> bool {
    fs::metadata(path)
      .is_ok_and(|metadata| metadata.st_flags() & Self::LOCKED != 0)
  }
}

#[cfg(not(target_os = "macos"))]
impl Library {
  fn locked(_path: &Utf8Path) -> bool {
    false
  }
}

#[cfg(unix)]
impl Library {
  fn sync(directory: &Utf8Path) -> io::Result<()> {
    File::open(directory)?.sync_all()
  }

  fn unlock(path: &Utf8Path) -> io::Result<()> {
    fs::set_permissions(path, Permissions::from_mode(0o600))
  }
}

#[cfg(not(unix))]
impl Library {
  fn sync(_directory: &Utf8Path) -> io::Result<()> {
    Ok(())
  }

  fn unlock(_path: &Utf8Path) -> io::Result<()> {
    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, std::time::Duration, tempfile::TempDir};

  #[cfg(target_os = "macos")]
  use std::{fs::FileTimes, os::darwin::fs::FileTimesExt, process::Command};

  fn library(notes: &[&str]) -> (TempDir, Library) {
    let directory = TempDir::new().unwrap();

    let root = Utf8Path::from_path(directory.path()).unwrap();

    for (age, note) in notes.iter().enumerate() {
      let path = root.join(note);

      fs::create_dir_all(path.parent().unwrap()).unwrap();

      File::create(path)
        .unwrap()
        .set_modified(
          SystemTime::UNIX_EPOCH
            + Duration::from_secs(u64::try_from(notes.len() - age).unwrap()),
        )
        .unwrap();
    }

    let library = Library::open(root).unwrap();

    (directory, library)
  }

  fn names<'a>(notes: impl IntoIterator<Item = &'a Note>) -> Vec<&'a str> {
    notes.into_iter().map(|note| note.name.as_str()).collect()
  }

  #[test]
  fn free() {
    #[track_caller]
    fn case(
      library: &Library,
      name: &str,
      current: Option<&str>,
      expected: &str,
    ) {
      assert_eq!(
        library.free(
          &name.parse().unwrap(),
          current.map(|current| current.parse().unwrap()).as_ref(),
        ),
        expected,
      );
    }

    let (_directory, library) = library(&["foo.md", "foo 2.md"]);

    case(&library, "bar", None, "bar");
    case(&library, "foo", None, "foo 3");
    case(&library, "foo", Some("foo"), "foo");
    case(&library, "foo", Some("foo 2"), "foo 2");
  }

  #[cfg(target_os = "macos")]
  #[test]
  fn keeping() {
    #[track_caller]
    fn case(path: &Utf8Path, old: &Utf8Path, created: SystemTime) {
      Library::write(path, "baz", Some(old)).unwrap();

      let tag = Command::new("xattr")
        .args(["-p", "foo", path.as_str()])
        .output()
        .unwrap();

      assert_eq!(tag.stdout, b"bar\n");
      assert_eq!(fs::metadata(path).unwrap().created().unwrap(), created);
      assert_eq!(Library::read(path).unwrap(), "baz");
    }

    let (directory, library) = library(&["foo.md"]);

    let [foo, bar] =
      ["foo", "bar"].map(|name| library.path(&name.parse().unwrap()));

    let created = SystemTime::UNIX_EPOCH + Duration::from_secs(1);

    File::options()
      .write(true)
      .open(&foo)
      .unwrap()
      .set_times(FileTimes::new().set_created(created))
      .unwrap();

    Command::new("xattr")
      .args(["-w", "foo", "bar", foo.as_str()])
      .status()
      .unwrap();

    case(&foo, &foo, created);
    case(&bar, &foo, created);

    let lock = |flag: &str| {
      Command::new("chflags")
        .args([flag, foo.as_str()])
        .status()
        .unwrap();
    };

    lock("uchg");

    assert_eq!(
      Library::write(&foo, "bob", Some(&foo))
        .unwrap_err()
        .to_string(),
      format!("failed to write note `{foo}`"),
    );

    lock("nouchg");

    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 2);
  }

  #[test]
  fn open() {
    let (_directory, library) = library(&[
      "foo.md",
      "bar/baz.md",
      ".git/qux.md",
      "bar/.hidden.md",
      "bob.txt",
    ]);

    assert_eq!(names(library.notes()), ["foo", "bar/baz"]);
  }

  #[test]
  fn trash() {
    let (_directory, mut library) = library(&["foo.md", "bar/baz.md"]);

    let root = library.root().to_owned();

    let name = "bar/baz".parse::<Name>().unwrap();

    Library::trash(&root, &name).unwrap();

    fs::write(library.path(&name), "bob").unwrap();

    Library::trash(&root, &name).unwrap();

    library.forget(&name);

    assert_eq!(names(library.notes()), ["foo"]);

    assert_eq!(names(Library::open(&root).unwrap().notes()), ["foo"]);

    assert_eq!(
      names(Library::open(root.join(Library::TRASH)).unwrap().notes()),
      ["bar/baz 2", "bar/baz"],
    );

    assert_eq!(
      Library::trash(&root, &name).unwrap_err().to_string(),
      format!("failed to move note `{}` to the trash", library.path(&name)),
    );
  }

  #[test]
  fn grep() {
    #[track_caller]
    fn case(
      library: &Library,
      text: &str,
      limit: usize,
      expected: &[(&str, &str)],
    ) {
      assert_eq!(
        library
          .grep(text, limit)
          .iter()
          .map(|hit| (hit.name.as_str(), hit.line.as_str()))
          .collect::<Vec<(&str, &str)>>(),
        expected,
      );
    }

    let (_directory, library) = library(&["foo.md", "bar.md", "baz.md"]);

    let write = |name: &str, text: &str| {
      fs::write(library.path(&name.parse().unwrap()), text).unwrap();
    };

    write("foo", "a\n  b FOO c  \nfoo");
    write("bar", "bob");
    write("baz", &format!("{}foo", "é".repeat(30)));

    let long = format!("…{}foo", "é".repeat(24));

    case(&library, "foo", 8, &[("foo", "b FOO c"), ("baz", &long)]);
    case(&library, "foo", 1, &[("foo", "b FOO c")]);
    case(&library, "qux", 8, &[]);
    case(&library, "", 8, &[]);
  }

  #[test]
  fn search() {
    #[track_caller]
    fn case(library: &Library, query: &str, expected: &[&str]) {
      assert_eq!(names(library.search(&Query::new(query))), expected);
    }

    let (_directory, library) =
      library(&["foo/bar.md", "bar foo.md", "foo.md", "baz.md"]);

    case(&library, "", &["foo/bar", "bar foo", "foo", "baz"]);
    case(&library, "foo", &["bar foo", "foo", "foo/bar"]);
    case(&library, "fb", &["foo/bar"]);
  }

  #[test]
  fn reorder() {
    let (_directory, mut library) = library(&["foo.md", "bar.md"]);

    library.touch(&"baz".parse().unwrap(), SystemTime::UNIX_EPOCH);
    library.rename(&"foo".parse().unwrap(), "bob".parse().unwrap());

    assert_eq!(names(library.notes()), ["baz", "bob", "bar"]);

    library.promote(&"bar".parse().unwrap());

    assert_eq!(names(library.notes()), ["bar", "baz", "bob"]);
  }

  #[test]
  fn write() {
    let (directory, library) = library(&[]);

    let path = library.path(&"foo/bar".parse().unwrap());

    Library::write(&path, "baz", None).unwrap();

    assert_eq!(
      Library::write(&path, "bob", None).unwrap_err().to_string(),
      format!("`{path}` already exists"),
    );

    assert_eq!(Library::read(&path).unwrap(), "baz");

    let mut permissions = fs::metadata(&path).unwrap().permissions();

    permissions.set_readonly(true);

    fs::set_permissions(&path, permissions.clone()).unwrap();

    Library::write(&path, "bob", Some(&path)).unwrap();

    assert_eq!(Library::read(&path).unwrap(), "bob");

    assert_eq!(fs::metadata(&path).unwrap().permissions(), permissions);

    assert_eq!(
      fs::read_dir(directory.path().join("foo"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect::<Vec<String>>(),
      ["bar.md"],
    );

    Library::remove(&path).unwrap();

    assert_eq!(
      Library::read(&path).unwrap_err().to_string(),
      format!("failed to read note `{path}`"),
    );
  }
}
