#[derive(Clone, Copy)]
pub(crate) struct Place {
  pub(crate) anchor: usize,
  pub(crate) focus: usize,
  pub(crate) scroll: Option<f32>,
}
