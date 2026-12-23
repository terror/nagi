use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Entry {
  Command(Command),
  Create(Name),
  Hit(Hit),
  Note(Name),
}
