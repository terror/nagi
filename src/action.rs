use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Action {
  Cover { around: bool, object: Object },
  Flip,
  Hunt { back: bool, word: bool },
  Insert(Opening),
  Join,
  Move(Motion),
  Operate(Operator, Target),
  Paste { before: bool },
  Redo,
  Repeat,
  Replace(char),
  Seek,
  Select { lines: bool },
  Undo,
}
