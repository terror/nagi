#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Operator {
  Change,
  Delete,
  Indent,
  Lower,
  Outdent,
  Toggle,
  Upper,
  Yank,
}
