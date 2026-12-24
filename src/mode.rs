#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Mode {
  Insert,
  Normal,
  Visual {
    anchor: usize,
    cursor: usize,
    lines: bool,
  },
}
