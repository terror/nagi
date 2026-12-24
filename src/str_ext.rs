use super::*;

pub(crate) trait StrExt {
  fn after(&self, at: usize) -> usize;

  fn before(&self, at: usize) -> usize;

  fn class(&self, at: usize, big: bool) -> Class;

  fn indent(&self, at: usize) -> usize;

  fn line(&self, at: usize) -> Range<usize>;

  fn rest(&self, at: usize) -> usize;
}

impl StrExt for str {
  fn after(&self, at: usize) -> usize {
    next_grapheme_boundary(self, at)
  }

  fn before(&self, at: usize) -> usize {
    prev_grapheme_boundary(self, at)
  }

  fn class(&self, at: usize, big: bool) -> Class {
    match self[at..].chars().next() {
      None => Class::Blank,
      Some(c) if c.is_whitespace() => Class::Blank,
      Some(c) if big || c.is_alphanumeric() || c == '_' => Class::Word,
      Some(_) => Class::Mark,
    }
  }

  fn indent(&self, at: usize) -> usize {
    let line = self.line(at);

    line.end - self[line].trim_start_matches([' ', '\t']).len()
  }

  fn line(&self, at: usize) -> Range<usize> {
    let start = self[..at].rfind('\n').map_or(0, |newline| newline + 1);

    let end = self[at..]
      .find('\n')
      .map_or(self.len(), |newline| at + newline);

    start..end
  }

  fn rest(&self, at: usize) -> usize {
    let at = self.floor_char_boundary(at);

    let line = self.line(at);

    if at == line.end && !line.is_empty() {
      self.before(at)
    } else {
      at
    }
  }
}
