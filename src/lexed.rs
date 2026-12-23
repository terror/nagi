use super::*;

pub(crate) struct Lexed {
  pub(crate) code: String,
  pub(crate) lang: Lang,
  pub(crate) tints: Vec<(Range<usize>, Tint)>,
}
