#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Leaving {
  App,
  Page,
}

impl Leaving {
  pub(crate) fn hint(self) -> &'static str {
    match self {
      Self::App => "Quit again to leave without saving",
      Self::Page => "Try again to leave this note anyway",
    }
  }
}
