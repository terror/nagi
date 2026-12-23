use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Entry {
  Create(Name),
  Note(Name),
}
