#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Block {
  pub closed: bool,
  pub end: usize,
  pub start: usize,
}
