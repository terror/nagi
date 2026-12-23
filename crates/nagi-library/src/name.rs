use super::*;

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Name(String);

impl Name {
  const EXTENSION: &str = ".md";
  const LENGTH: usize = 80;
  const UNTITLED: &str = "Untitled";

  pub fn as_str(&self) -> &str {
    &self.0
  }

  fn checked(name: &str) -> Result<Self, NameError> {
    if name.is_empty() {
      return Err(NameError::Empty);
    }

    if name.starts_with('/') {
      return Err(NameError::Absolute);
    }

    if name.chars().any(char::is_control) {
      return Err(NameError::Control);
    }

    for segment in name.split('/') {
      if segment.is_empty() {
        return Err(NameError::Folder);
      }

      if segment.starts_with('.') {
        return Err(NameError::Hidden);
      }
    }

    Ok(Self(name.into()))
  }

  pub fn folder(&self) -> Option<&str> {
    self.0.rsplit_once('/').map(|(folder, _)| folder)
  }

  pub fn from_path(path: &Utf8Path) -> Option<Self> {
    Self::checked(path.as_str().strip_suffix(Self::EXTENSION)?).ok()
  }

  #[must_use]
  pub fn numbered(&self, number: usize) -> Self {
    Self(format!("{} {number}", self.0))
  }

  pub fn path(&self) -> Utf8PathBuf {
    format!("{}{}", self.0, Self::EXTENSION).into()
  }

  pub fn title(&self) -> &str {
    self.0.rsplit('/').next().unwrap()
  }

  pub fn titled(text: &str) -> Self {
    let title = text
      .lines()
      .map(str::trim)
      .find(|line| !line.is_empty())
      .unwrap_or_default()
      .trim_start_matches('#')
      .replace(|c: char| c.is_control() || matches!(c, '/' | ':'), " ");

    let title = title
      .split_whitespace()
      .collect::<Vec<&str>>()
      .join(" ")
      .trim_start_matches('.')
      .chars()
      .take(Self::LENGTH)
      .collect::<String>();

    let title = title.trim();

    if title.is_empty() {
      Self(Self::UNTITLED.into())
    } else {
      Self(title.into())
    }
  }
}

impl Display for Name {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    Display::fmt(&self.0, f)
  }
}

impl FromStr for Name {
  type Err = NameError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    let name = s.trim();

    Self::checked(
      name
        .strip_suffix(Self::EXTENSION)
        .unwrap_or(name)
        .trim_end(),
    )
  }
}

impl PartialEq<&str> for Name {
  fn eq(&self, other: &&str) -> bool {
    self.0 == *other
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn from_path() {
    #[track_caller]
    fn case(path: &str, expected: Option<&str>) {
      assert_eq!(
        Name::from_path(Utf8Path::new(path))
          .as_ref()
          .map(Name::as_str),
        expected,
      );
    }

    case("foo.md", Some("foo"));
    case("foo/bar.md.md", Some("foo/bar.md"));
    case("foo.txt", None);
    case(".md", None);
  }

  #[test]
  fn from_str() {
    #[track_caller]
    fn case(name: &str, expected: Result<&str, NameError>) {
      assert_eq!(
        name.parse::<Name>().as_ref().map(Name::as_str),
        expected.as_deref(),
      );
    }

    case(" foo bar.md ", Ok("foo bar"));
    case("foo/bar", Ok("foo/bar"));
    case("", Err(NameError::Empty));
    case(".md", Err(NameError::Empty));
    case("/foo", Err(NameError::Absolute));
    case("foo\tbar", Err(NameError::Control));
    case("foo//bar", Err(NameError::Folder));
    case("foo/../bar", Err(NameError::Hidden));
  }

  #[test]
  fn parts() {
    let name = "foo/bar/baz".parse::<Name>().unwrap();

    assert_eq!(name.folder(), Some("foo/bar"));
    assert_eq!(name.title(), "baz");
    assert_eq!(name.path(), "foo/bar/baz.md");
    assert_eq!(name.numbered(2), "foo/bar/baz 2");
    assert_eq!(name.to_string(), "foo/bar/baz");
  }

  #[test]
  fn titled() {
    #[track_caller]
    fn case(text: &str, expected: &str) {
      assert_eq!(Name::titled(text), expected);
    }

    case("", "Untitled");
    case("\n\n## foo  bar\nbaz", "foo bar");
    case("foo/bar: baz", "foo bar baz");
    case("...", "Untitled");
    case(&"é".repeat(81), &"é".repeat(80));
  }
}
