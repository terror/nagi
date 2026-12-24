use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Target {
  Extent { lines: bool, size: usize },
  Lines,
  Motion(Motion),
  Object { around: bool, object: Object },
  Selection,
}
