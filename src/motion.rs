use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Motion {
  Again {
    back: bool,
  },
  Back {
    big: bool,
  },
  Down,
  End {
    big: bool,
  },
  EndBack {
    big: bool,
  },
  Find {
    again: bool,
    back: bool,
    c: char,
    till: bool,
  },
  First,
  Indent,
  Last,
  Left,
  LineEnd,
  LineStart,
  Match,
  ParagraphBack,
  ParagraphForward,
  Right,
  Up,
  Word {
    big: bool,
  },
}

impl Motion {
  pub(crate) fn apply(
    self,
    text: &str,
    at: usize,
    count: Option<usize>,
    column: usize,
  ) -> Option<usize> {
    let times = count.unwrap_or(1);

    let to = match self {
      Self::Down | Self::Up => {
        let line = Self::lines(text, at, times, self == Self::Up);

        if line == text.line(at) {
          return None;
        }

        Self::place(text, line, column)
      }
      Self::Find {
        again,
        back,
        c,
        till,
      } => {
        let from = if !(again && till) {
          at
        } else if back {
          text.before(at)
        } else {
          text.after(at)
        };

        return Self::find(text, from, text.line(at), times, back, c, till);
      }
      Self::First => text.indent(Self::nth(text, times)),
      Self::Indent => text.indent(at),
      Self::Last => {
        text.indent(count.map_or(text.len(), |count| Self::nth(text, count)))
      }
      Self::LineEnd => Self::lines(text, at, times - 1, false).end,
      Self::LineStart => text.line(at).start,
      Self::Match => return Self::pair(text, at),
      Self::Again { .. }
      | Self::Back { .. }
      | Self::End { .. }
      | Self::EndBack { .. }
      | Self::Left
      | Self::ParagraphBack
      | Self::ParagraphForward
      | Self::Right
      | Self::Word { .. } => {
        let to = iter::successors(Some(at), |at| self.step(text, *at))
          .take(times + 1)
          .last()
          .unwrap_or(at);

        if to == at {
          return None;
        }

        to
      }
    };

    Some(to)
  }

  fn back(text: &str, at: usize, big: bool) -> usize {
    let mut at = text.before(at);

    while at > 0
      && text.class(at, big) == Class::Blank
      && !text.line(at).is_empty()
    {
      at = text.before(at);
    }

    let class = text.class(at, big);

    if class == Class::Blank {
      return at;
    }

    while at > 0 && text.class(text.before(at), big) == class {
      at = text.before(at);
    }

    at
  }

  fn end(text: &str, at: usize, big: bool) -> usize {
    let mut at = text.after(at);

    while at < text.len() && text.class(at, big) == Class::Blank {
      at = text.after(at);
    }

    if at == text.len() {
      return text.before(at);
    }

    Self::run(text, at, big)
  }

  fn end_back(text: &str, at: usize, big: bool) -> usize {
    let class = text.class(at, big);

    let mut at = at;

    while at > 0 && class != Class::Blank && text.class(at, big) == class {
      at = text.before(at);
    }

    while at > 0
      && text.class(at, big) == Class::Blank
      && !(class == Class::Blank && text.line(at).is_empty())
    {
      at = text.before(at);
    }

    at
  }

  fn find(
    text: &str,
    from: usize,
    line: Range<usize>,
    times: usize,
    back: bool,
    c: char,
    till: bool,
  ) -> Option<usize> {
    if back {
      let (found, _) = text
        .get(line.start..from)?
        .rmatch_indices(c)
        .nth(times - 1)?;

      let found = line.start + found;

      Some(if till { text.after(found) } else { found })
    } else {
      let start = text.after(from);

      let (found, _) =
        text.get(start..line.end)?.match_indices(c).nth(times - 1)?;

      let found = start + found;

      Some(if till { text.before(found) } else { found })
    }
  }

  pub(crate) fn inclusive(self) -> bool {
    matches!(
      self,
      Self::End { .. }
        | Self::EndBack { .. }
        | Self::Find { back: false, .. }
        | Self::Match
    )
  }

  pub(crate) fn lines(
    text: &str,
    at: usize,
    times: usize,
    back: bool,
  ) -> Range<usize> {
    let mut line = text.line(at);

    for _ in 0..times {
      if back && line.start > 0 {
        line = text.line(line.start - 1);
      } else if !back && line.end < text.len() {
        line = text.line(line.end + 1);
      } else {
        break;
      }
    }

    line
  }

  pub(crate) fn linewise(self) -> bool {
    matches!(self, Self::Down | Self::First | Self::Last | Self::Up)
  }

  fn nth(text: &str, line: usize) -> usize {
    match line.checked_sub(2) {
      None => 0,
      Some(newline) => text
        .match_indices('\n')
        .nth(newline)
        .or_else(|| text.rmatch_indices('\n').next())
        .map_or(0, |(newline, _)| newline + 1),
    }
  }

  fn pair(text: &str, at: usize) -> Option<usize> {
    const PAIRS: [(char, char); 3] = [('(', ')'), ('[', ']'), ('{', '}')];

    let (at, c) = text[at..text.line(at).end]
      .char_indices()
      .find(|(_, c)| PAIRS.iter().any(|(open, close)| c == open || c == close))
      .map(|(offset, c)| (at + offset, c))?;

    let (open, close) = PAIRS
      .into_iter()
      .find(|(open, close)| c == *open || c == *close)?;

    if c == open {
      Self::seek(text[at..].char_indices(), open, close)
        .map(|offset| at + offset)
    } else {
      Self::seek(text[..=at].char_indices().rev(), close, open)
    }
  }

  fn paragraph(text: &str, at: usize, back: bool) -> usize {
    let mut line = text.line(at);

    let mut inside = false;

    loop {
      if inside && line.is_empty() {
        return line.start;
      }

      inside |= !line.is_empty();

      let next = Self::lines(text, line.start, 1, back);

      if next == line {
        return if back { 0 } else { text.len() };
      }

      line = next;
    }
  }

  fn place(text: &str, line: Range<usize>, column: usize) -> usize {
    iter::successors(Some(line.start), |at| {
      (*at < line.end).then(|| text.after(*at))
    })
    .take_while(|at| *at < line.end || *at == line.start)
    .take(column.saturating_add(1))
    .last()
    .unwrap_or(line.start)
  }

  pub(crate) fn run(text: &str, at: usize, big: bool) -> usize {
    let class = text.class(at, big);

    let mut at = at;

    loop {
      let next = text.after(at);

      if next == text.len() || text.class(next, big) != class {
        return at;
      }

      at = next;
    }
  }

  pub(crate) fn seek(
    chars: impl Iterator<Item = (usize, char)>,
    open: char,
    close: char,
  ) -> Option<usize> {
    let mut depth = 0_usize;

    for (at, c) in chars {
      if c == open {
        depth += 1;
      } else if c == close {
        depth = depth.saturating_sub(1);

        if depth == 0 {
          return Some(at);
        }
      }
    }

    None
  }

  fn step(self, text: &str, at: usize) -> Option<usize> {
    let line = text.line(at);

    let back = matches!(
      self,
      Self::Back { .. } | Self::EndBack { .. } | Self::ParagraphBack
    );

    if back && at == 0 || !back && self != Self::Left && at == text.len() {
      return None;
    }

    match self {
      Self::Back { big } => Some(Self::back(text, at, big)),
      Self::End { big } => Some(Self::end(text, at, big)),
      Self::EndBack { big } => Some(Self::end_back(text, at, big)),
      Self::Left => (at > line.start).then(|| text.before(at)),
      Self::ParagraphBack => Some(Self::paragraph(text, at, true)),
      Self::ParagraphForward => Some(Self::paragraph(text, at, false)),
      Self::Right => (at < line.end).then(|| text.after(at)),
      Self::Word { big } => Some(Self::word(text, at, big)),
      Self::Again { .. }
      | Self::Down
      | Self::Find { .. }
      | Self::First
      | Self::Indent
      | Self::Last
      | Self::LineEnd
      | Self::LineStart
      | Self::Match
      | Self::Up => None,
    }
  }

  fn word(text: &str, at: usize, big: bool) -> usize {
    let mut to = if text.class(at, big) == Class::Blank {
      at
    } else {
      text.after(Self::run(text, at, big))
    };

    while to < text.len()
      && text.class(to, big) == Class::Blank
      && (to == at || !text.line(to).is_empty())
    {
      to = text.after(to);
    }

    to
  }
}
