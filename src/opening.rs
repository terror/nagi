#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Opening {
  Above,
  After,
  Before,
  Below,
  End,
  Start,
}
