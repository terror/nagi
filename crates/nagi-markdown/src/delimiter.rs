#[derive(Clone, Copy, Debug)]
pub(crate) struct Delimiter {
  pub(crate) byte: u8,
  pub(crate) closes: bool,
  pub(crate) len: usize,
  pub(crate) opens: bool,
  pub(crate) original: usize,
  pub(crate) start: usize,
}

impl Delimiter {
  pub(crate) fn matches(self, closer: Self) -> bool {
    self.opens
      && self.len > 0
      && self.byte == closer.byte
      && !((self.closes || closer.opens)
        && (self.original + closer.original).is_multiple_of(3)
        && !(self.original.is_multiple_of(3)
          && closer.original.is_multiple_of(3)))
  }

  pub(crate) fn new(text: &str, start: usize, len: usize) -> Self {
    let byte = text.as_bytes()[start];

    let before = text[..start].chars().next_back();
    let after = text[start + len..].chars().next();

    let space = |c: Option<char>| c.is_none_or(char::is_whitespace);

    let punctuation = |c: Option<char>| {
      c.is_some_and(|c| !c.is_alphanumeric() && !c.is_whitespace())
    };

    let left = !space(after)
      && (!punctuation(after) || space(before) || punctuation(before));

    let right = !space(before)
      && (!punctuation(before) || space(after) || punctuation(after));

    let (opens, closes) = if byte == b'_' {
      (
        left && (!right || punctuation(before)),
        right && (!left || punctuation(after)),
      )
    } else {
      (left, right)
    };

    Self {
      byte,
      closes,
      len,
      opens,
      original: len,
      start,
    }
  }
}
