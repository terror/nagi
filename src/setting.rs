use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Setting {
  Appearance,
  Count,
  Focus,
  Folder,
  Font,
  Size,
  Vim,
  Width,
}

impl Setting {
  pub(crate) const ALL: [Self; 8] = [
    Self::Folder,
    Self::Font,
    Self::Size,
    Self::Width,
    Self::Appearance,
    Self::Focus,
    Self::Count,
    Self::Vim,
  ];

  pub(crate) fn key(self) -> &'static str {
    match self {
      Self::Appearance => "appearance",
      Self::Count => "count",
      Self::Focus => "focus",
      Self::Folder => "folder",
      Self::Font => "font",
      Self::Size => "size",
      Self::Vim => "vim",
      Self::Width => "width",
    }
  }

  pub(crate) fn next(self) -> Self {
    self.offset(1)
  }

  fn offset(self, by: usize) -> Self {
    let index = Self::ALL
      .iter()
      .position(|setting| *setting == self)
      .unwrap_or_default();

    Self::ALL[(index + by) % Self::ALL.len()]
  }

  pub(crate) fn options(self) -> Vec<String> {
    fn titles<T: Copy>(all: &[T], title: fn(T) -> &'static str) -> Vec<String> {
      all.iter().map(|option| title(*option).into()).collect()
    }

    match self {
      Self::Appearance => titles(&Appearance::ALL, Appearance::title),
      Self::Count | Self::Focus | Self::Vim => vec!["Off".into(), "On".into()],
      Self::Folder => Vec::new(),
      Self::Font => titles(&Font::ALL, Font::title),
      Self::Size => (Size::MIN..=Size::MAX)
        .map(|size| size.to_string())
        .collect(),
      Self::Width => titles(&Width::ALL, Width::title),
    }
  }

  pub(crate) fn previous(self) -> Self {
    self.offset(Self::ALL.len() - 1)
  }

  pub(crate) fn title(self) -> &'static str {
    match self {
      Self::Appearance => "Appearance",
      Self::Count => "Word count",
      Self::Focus => "Focus mode",
      Self::Folder => "Notes folder",
      Self::Font => "Font",
      Self::Size => "Text size",
      Self::Vim => "Vim keys",
      Self::Width => "Line width",
    }
  }
}
