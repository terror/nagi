#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Fence {
  pub(crate) byte: u8,
  pub(crate) len: usize,
}
