use super::*;

pub(crate) struct Home {
  pub(crate) asked: Name,
  pub(crate) document: u64,
  pub(crate) modified: Option<SystemTime>,
  pub(crate) saved: Name,
}
