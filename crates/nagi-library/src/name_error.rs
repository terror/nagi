use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum NameError {
  #[snafu(display("note names cannot start with `/`"))]
  Absolute,
  #[snafu(display("note names cannot contain control characters"))]
  Control,
  #[snafu(display("note names cannot be empty"))]
  Empty,
  #[snafu(display("note names cannot contain empty folders"))]
  Folder,
  #[snafu(display("note names cannot start with `.`"))]
  Hidden,
}
