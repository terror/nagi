use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Title {
  Derived(Name),
  Given(Name),
  Untitled,
}

impl Title {
  pub(crate) fn name(&self) -> Option<&Name> {
    match self {
      Self::Derived(name) | Self::Given(name) => Some(name),
      Self::Untitled => None,
    }
  }

  pub(crate) fn rename(&mut self, name: Name) {
    *self = match self {
      Self::Derived(_) | Self::Untitled => Self::Derived(name),
      Self::Given(_) => Self::Given(name),
    };
  }
}
