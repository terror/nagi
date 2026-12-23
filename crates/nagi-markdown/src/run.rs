use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Run {
  pub end: usize,
  pub start: usize,
  pub style: Style,
}
