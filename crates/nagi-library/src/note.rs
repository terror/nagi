use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Note {
  pub modified: SystemTime,
  pub name: Name,
}
