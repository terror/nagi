use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Entry {
  Command(Command),
  Create(Name),
  Note(Name),
}
