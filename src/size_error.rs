use super::*;

#[derive(Debug, PartialEq, Snafu)]
#[snafu(display(
  "text size {size} is not between {} and {}",
  Size::MIN,
  Size::MAX
))]
pub(crate) struct SizeError {
  pub(crate) size: u8,
}
