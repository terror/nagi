use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Tint {
  Comment,
  Keyword,
  Literal,
  Punctuation,
}

impl Tint {
  pub(crate) fn new(token: Token) -> Option<Self> {
    match token.name().split('.').next().unwrap_or_default() {
      "boolean" | "constant" | "number" | "string" => Some(Self::Literal),
      "comment" => Some(Self::Comment),
      "keyword" => Some(Self::Keyword),
      "operator" | "punctuation" => Some(Self::Punctuation),
      _ => None,
    }
  }
}
