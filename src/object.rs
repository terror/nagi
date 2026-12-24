use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Object {
  Pair { close: char, open: char },
  Paragraph,
  Quote(char),
  Word { big: bool },
}

impl Object {
  pub(crate) fn find(
    self,
    text: &str,
    at: usize,
    around: bool,
  ) -> Option<Range<usize>> {
    match self {
      Self::Pair { close, open } => Self::pair(text, at, around, open, close),
      Self::Paragraph => Some(Self::paragraph(text, at, around)),
      Self::Quote(quote) => Self::quote(text, at, around, quote),
      Self::Word { big } => Self::word(text, at, around, big),
    }
  }

  pub(crate) fn new(c: char) -> Option<Self> {
    Some(match c {
      '"' | '\'' | '`' => Self::Quote(c),
      '(' | ')' | 'b' => Self::Pair {
        close: ')',
        open: '(',
      },
      '<' | '>' => Self::Pair {
        close: '>',
        open: '<',
      },
      'B' | '{' | '}' => Self::Pair {
        close: '}',
        open: '{',
      },
      'W' => Self::Word { big: true },
      '[' | ']' => Self::Pair {
        close: ']',
        open: '[',
      },
      'p' => Self::Paragraph,
      'w' => Self::Word { big: false },
      _ => return None,
    })
  }

  fn pair(
    text: &str,
    at: usize,
    around: bool,
    open: char,
    close: char,
  ) -> Option<Range<usize>> {
    let start = if text[at..].starts_with(open) {
      at
    } else {
      let mut depth = 0_usize;

      text[..at].char_indices().rev().find_map(|(at, c)| {
        if c == close {
          depth += 1;
        } else if c == open {
          if depth == 0 {
            return Some(at);
          }

          depth -= 1;
        }

        None
      })?
    };

    let end = start + Motion::seek(text[start..].char_indices(), open, close)?;

    Some(if around {
      start..end + close.len_utf8()
    } else {
      start + open.len_utf8()..end
    })
  }

  fn paragraph(text: &str, at: usize, around: bool) -> Range<usize> {
    let line = text.line(at);

    let extend = |from: Range<usize>, back: bool, blank: bool| {
      iter::successors(Some(from), |line| {
        let next = Motion::lines(text, line.start, 1, back);

        (next != *line && next.is_empty() == blank).then_some(next)
      })
      .last()
      .unwrap_or_default()
    };

    let blank = line.is_empty();

    let start = extend(line.clone(), true, blank);

    let end = extend(line, false, blank);

    if !around {
      return start.start..end.end;
    }

    let after = extend(end.clone(), false, !blank);

    if after == end {
      extend(start, true, !blank).start..end.end
    } else {
      start.start..after.end
    }
  }

  fn quote(
    text: &str,
    at: usize,
    around: bool,
    quote: char,
  ) -> Option<Range<usize>> {
    let line = text.line(at);

    let quotes = text[line.clone()]
      .match_indices(quote)
      .map(|(offset, _)| line.start + offset)
      .filter(|at| !text[line.start..*at].ends_with('\\'))
      .collect::<Vec<usize>>();

    let (start, end) = quotes
      .as_chunks::<2>()
      .0
      .iter()
      .map(|[start, end]| (*start, *end))
      .find(|(_, end)| at <= *end)?;

    if !around {
      return Some(start + 1..end);
    }

    Some(Self::spaced(text, start..end + 1))
  }

  fn spaced(text: &str, range: Range<usize>) -> Range<usize> {
    let line = text.line(range.start);

    let after = &text[range.end..line.end.max(range.end)];

    let after = after.len() - after.trim_start_matches([' ', '\t']).len();

    if after > 0 {
      return range.start..range.end + after;
    }

    line.start
      + text[line.start..range.start]
        .trim_end_matches([' ', '\t'])
        .len()..range.end
  }

  fn word(
    text: &str,
    at: usize,
    around: bool,
    big: bool,
  ) -> Option<Range<usize>> {
    let line = text.line(at);

    if at >= line.end {
      return None;
    }

    let class = text.class(at, big);

    let start = iter::successors(Some(at), |at| {
      (*at > line.start)
        .then(|| text.before(*at))
        .filter(|at| text.class(*at, big) == class)
    })
    .last()?;

    let end = |at: usize| text.after(Motion::run(text, at, big)).min(line.end);

    let range = start..end(at);

    Some(if !around {
      range
    } else if class != Class::Blank {
      Self::spaced(text, range)
    } else if range.end < line.end {
      range.start..end(range.end)
    } else {
      range
    })
  }
}
