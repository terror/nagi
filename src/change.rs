use super::*;

#[derive(Clone, Debug)]
pub(crate) struct Change {
  pub(crate) action: Action,
  pub(crate) count: Option<usize>,
  pub(crate) text: Option<String>,
}
