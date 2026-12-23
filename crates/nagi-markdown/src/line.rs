use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Line {
  pub(crate) fence: Option<Fence>,
  pub(crate) len: usize,
  pub(crate) runs: Vec<Run>,
}
