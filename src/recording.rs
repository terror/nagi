#[derive(Clone, Copy, Debug)]
pub(crate) struct Recording {
  pub(crate) before: usize,
  pub(crate) len: usize,
  pub(crate) start: usize,
}
