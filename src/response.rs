use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Response {
  Edited,
  Handled,
  Hunt {
    back: bool,
    word: Option<Range<usize>>,
  },
  Ignored,
  Seek,
  Travel {
    down: bool,
  },
}
