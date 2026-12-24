use super::*;

#[derive(Debug, Default)]
pub(crate) struct Scanner {
  brackets: Vec<usize>,
  delimiters: Vec<Delimiter>,
  styles: Vec<Style>,
}

impl Scanner {
  const LOOKBACK: usize = 256;
  const REACH: usize = 4096;
  const WIKI: usize = 256;

  fn block(&mut self, text: &str, fence: Option<Fence>) -> Option<Fence> {
    let bytes = text.as_bytes();

    let indent = bytes.iter().take_while(|byte| **byte == b' ').count();

    let rest = &bytes[indent..];

    if let Some(open) = fence {
      if indent < 4 && Self::closes(rest, open) {
        self.paint(0..bytes.len(), Style::CODE_BLOCK | Style::MARKER);
        return None;
      }

      self.paint(0..bytes.len(), Style::CODE_BLOCK);

      return Some(open);
    }

    if indent < 4 {
      if let Some(open) = Self::opens(rest) {
        self.paint(0..bytes.len(), Style::CODE_BLOCK | Style::MARKER);
        return Some(open);
      }

      if Self::rule(rest) {
        self.paint(0..bytes.len(), Style::MARKER | Style::RULE);
        return None;
      }
    }

    let start = self.container(bytes, indent);

    self.inline(text, start);

    None
  }

  fn bullet(bytes: &[u8]) -> Option<usize> {
    let len = match bytes.first()? {
      b'*' | b'+' | b'-' => 1,
      b'0'..=b'9' => {
        let digits = bytes
          .iter()
          .take_while(|byte| byte.is_ascii_digit())
          .count();

        if digits > 9 || !matches!(bytes.get(digits), Some(b')' | b'.')) {
          return None;
        }

        digits + 1
      }
      _ => return None,
    };

    (bytes.get(len) == Some(&b' ')).then_some(len)
  }

  fn close(&mut self, bytes: &[u8], at: usize) -> usize {
    let Some(open) = self.brackets.pop() else {
      return at + 1;
    };

    if bytes.get(at + 1) != Some(&b'(') {
      return at + 1;
    }

    let from = at + 2;

    let limit = bytes.len().min(from + Self::REACH);

    let mut depth = 0usize;

    for (offset, byte) in bytes[from..limit].iter().enumerate() {
      match byte {
        b'(' => depth += 1,
        b')' if depth == 0 => {
          let end = from + offset;

          self.paint(open..open + 1, Style::MARKER);
          self.paint(open + 1..at, Style::LINK);
          self.paint(at..from, Style::MARKER);
          self.paint(from..end, Style::URL);
          self.paint(end..end + 1, Style::MARKER);

          self.brackets.clear();

          return end + 1;
        }
        b')' => depth -= 1,
        _ => {}
      }
    }

    at + 1
  }

  fn closes(bytes: &[u8], fence: Fence) -> bool {
    let len = bytes.iter().take_while(|byte| **byte == fence.byte).count();

    len >= fence.len
      && bytes[len..].iter().all(|byte| matches!(byte, b'\t' | b' '))
  }

  fn code(&mut self, bytes: &[u8], at: usize) -> usize {
    let len = Self::run(bytes, at);

    let from = at + len;

    let limit = bytes.len().min(from + Self::REACH);

    let mut close = from;

    while close < limit {
      if bytes[close] != b'`' {
        close += 1;
        continue;
      }

      let run = Self::run(bytes, close);

      if run == len {
        self.paint(at..from, Style::CODE | Style::MARKER);
        self.paint(from..close, Style::CODE);
        self.paint(close..close + len, Style::CODE | Style::MARKER);

        return close + len;
      }

      close += run;
    }

    from
  }

  fn container(&mut self, bytes: &[u8], mut at: usize) -> usize {
    let mut quote = false;

    while bytes.get(at) == Some(&b'>') {
      self.paint(at..at + 1, Style::MARKER);
      at += 1 + usize::from(bytes.get(at + 1) == Some(&b' '));
      quote = true;
    }

    if let Some(len) = Self::bullet(&bytes[at..]) {
      self.paint(at..at + len, Style::MARKER);

      at += len + 1;

      if matches!(&bytes[at..], [b'[', b' ' | b'X' | b'x', b']', b' ', ..]) {
        self.paint(at..at + 3, Style::MARKER);
        at += 4;
      }
    }

    if let Some(level) = Self::heading(&bytes[at..]) {
      let end = at + usize::from(level);

      self.paint(at..end, Style::MARKER);
      self.paint(at..bytes.len(), Style::heading(level));

      at = (end + 1).min(bytes.len());
    }

    if quote {
      self.paint(at..bytes.len(), Style::QUOTE);
    }

    at
  }

  fn delimiter(&mut self, text: &str, at: usize) -> usize {
    let bytes = text.as_bytes();

    let len = Self::run(bytes, at);

    if bytes[at] != b'~' || len == 2 {
      self.delimiters.push(Delimiter::new(text, at, len));
    }

    at + len
  }

  fn emphasis(&mut self) {
    let mut at = 0;

    while at < self.delimiters.len() {
      let closer = self.delimiters[at];

      let opener = if closer.closes && closer.len > 0 {
        (at.saturating_sub(Self::LOOKBACK)..at)
          .rev()
          .find(|index| self.delimiters[*index].matches(closer))
      } else {
        None
      };

      let Some(index) = opener else {
        at += 1;
        continue;
      };

      let opener = self.delimiters[index];

      let (len, style) = if closer.byte == b'~' {
        (2, Style::STRIKE)
      } else if opener.len >= 2 && closer.len >= 2 {
        (2, Style::STRONG)
      } else {
        (1, Style::EMPHASIS)
      };

      let inner = opener.start + opener.len;

      self.paint(inner - len..inner, Style::MARKER);
      self.paint(closer.start..closer.start + len, Style::MARKER);
      self.paint(inner..closer.start, style);

      self.delimiters[index].len -= len;
      self.delimiters[at].len -= len;
      self.delimiters[at].start += len;

      for delimiter in &mut self.delimiters[index + 1..at] {
        delimiter.len = 0;
      }
    }
  }

  fn heading(bytes: &[u8]) -> Option<u8> {
    let level = bytes.iter().take_while(|byte| **byte == b'#').count();

    u8::try_from(level).ok().filter(|level| {
      (1..=6).contains(level)
        && matches!(bytes.get(usize::from(*level)), None | Some(b' '))
    })
  }

  fn inline(&mut self, text: &str, start: usize) {
    let bytes = text.as_bytes();

    self.brackets.clear();
    self.delimiters.clear();

    let mut at = start;

    while at < bytes.len() {
      at = match bytes[at] {
        b'\\' if bytes.get(at + 1).is_some_and(u8::is_ascii_punctuation) => {
          self.paint(at..at + 1, Style::MARKER);
          at + 2
        }
        b'`' => self.code(bytes, at),
        b'[' => self.open(bytes, at),
        b']' => self.close(bytes, at),
        b'*' | b'_' | b'~' => self.delimiter(text, at),
        b'h' => self.url(bytes, at),
        _ => at + 1,
      };
    }

    self.emphasis();
  }

  pub(crate) fn line(&mut self, line: &str, fence: Option<Fence>) -> Line {
    let text = line.strip_suffix('\n').unwrap_or(line);
    let text = text.strip_suffix('\r').unwrap_or(text);

    self.styles.clear();
    self.styles.resize(text.len(), Style::default());

    let fence = self.block(text, fence);

    Line {
      fence,
      len: line.len(),
      runs: self.runs(),
    }
  }

  fn open(&mut self, bytes: &[u8], at: usize) -> usize {
    if bytes.get(at + 1) == Some(&b'[') {
      let from = at + 2;

      let limit = bytes.len().min(from + Self::WIKI);

      if let Some(len) =
        bytes[from..limit].windows(2).position(|pair| pair == b"]]")
        && len > 0
      {
        let close = from + len;

        self.paint(at..from, Style::MARKER);
        self.paint(from..close, Style::LINK);
        self.paint(close..close + 2, Style::MARKER);

        return close + 2;
      }
    }

    self.brackets.push(at);

    at + 1
  }

  fn opens(bytes: &[u8]) -> Option<Fence> {
    let byte = bytes
      .first()
      .copied()
      .filter(|byte| matches!(byte, b'`' | b'~'))?;

    let len = Self::run(bytes, 0);

    (len >= 3 && !(byte == b'`' && bytes[len..].contains(&b'`')))
      .then_some(Fence { byte, len })
  }

  fn paint(&mut self, range: Range<usize>, style: Style) {
    for painted in &mut self.styles[range] {
      *painted |= style;
    }
  }

  fn rule(bytes: &[u8]) -> bool {
    let Some(byte) = bytes
      .first()
      .copied()
      .filter(|byte| matches!(byte, b'*' | b'-' | b'_'))
    else {
      return false;
    };

    let mut count = 0;

    for other in bytes {
      if *other == byte {
        count += 1;
      } else if !matches!(other, b'\t' | b' ') {
        return false;
      }
    }

    count >= 3
  }

  fn run(bytes: &[u8], at: usize) -> usize {
    bytes[at..]
      .iter()
      .take_while(|byte| **byte == bytes[at])
      .count()
  }

  fn runs(&self) -> Vec<Run> {
    let mut runs = Vec::new();

    let mut start = 0;

    for end in 1..=self.styles.len() {
      if self.styles.get(end) == Some(&self.styles[start]) {
        continue;
      }

      if !self.styles[start].is_empty() {
        runs.push(Run {
          end,
          start,
          style: self.styles[start],
        });
      }

      start = end;
    }

    runs
  }

  fn url(&mut self, bytes: &[u8], at: usize) -> usize {
    let rest = &bytes[at..];

    if !(rest.starts_with(b"https://") || rest.starts_with(b"http://"))
      || at
        .checked_sub(1)
        .is_some_and(|before| bytes[before].is_ascii_alphanumeric())
    {
      return at + 1;
    }

    let mut end = at
      + rest
        .iter()
        .take_while(|byte| {
          !byte.is_ascii_whitespace() && !matches!(**byte, b'<' | b'>')
        })
        .count();

    while matches!(
      bytes[end - 1],
      b'!' | b')' | b',' | b'.' | b':' | b';' | b'?'
    ) {
      end -= 1;
    }

    self.paint(at..end, Style::LINK);

    end
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  const M: Style = Style::MARKER;

  #[track_caller]
  fn case(
    text: &str,
    fence: Option<Fence>,
    expected: &[(usize, usize, Style)],
    after: Option<Fence>,
  ) {
    let line = Scanner::default().line(text, fence);

    assert_eq!(
      line
        .runs
        .iter()
        .map(|run| (run.start, run.end, run.style))
        .collect::<Vec<(usize, usize, Style)>>(),
      expected,
    );

    assert_eq!(line.fence, after);
  }

  #[test]
  fn blocks() {
    let h = Style::heading(2);

    case("foo", None, &[], None);
    case(
      "# foo",
      None,
      &[(0, 1, Style::heading(1) | M), (1, 5, Style::heading(1))],
      None,
    );
    case(
      "## foo *bar*\n",
      None,
      &[
        (0, 2, h | M),
        (2, 7, h),
        (7, 8, h | M),
        (8, 11, h | Style::EMPHASIS),
        (11, 12, h | M),
      ],
      None,
    );
    case("####### foo", None, &[], None);
    case("> foo", None, &[(0, 1, M), (2, 5, Style::QUOTE)], None);
    case("- [x] foo", None, &[(0, 1, M), (2, 5, M)], None);
    case("12. foo", None, &[(0, 3, M)], None);
    case("- - -", None, &[(0, 5, M | Style::RULE)], None);
  }

  #[test]
  fn fences() {
    let fence = Some(Fence { byte: b'`', len: 3 });

    case("```foo\n", None, &[(0, 6, Style::CODE_BLOCK | M)], fence);
    case("# foo", fence, &[(0, 5, Style::CODE_BLOCK)], fence);
    case("~~~", fence, &[(0, 3, Style::CODE_BLOCK)], fence);
    case("````  ", fence, &[(0, 6, Style::CODE_BLOCK | M)], None);
    case(
      "```foo```",
      None,
      &[
        (0, 3, Style::CODE | M),
        (3, 6, Style::CODE),
        (6, 9, Style::CODE | M),
      ],
      None,
    );
  }

  #[test]
  fn inline() {
    let e = Style::EMPHASIS;
    let s = Style::STRONG;

    case(
      "*foo* **bar**",
      None,
      &[
        (0, 1, M),
        (1, 4, e),
        (4, 5, M),
        (6, 8, M),
        (8, 11, s),
        (11, 13, M),
      ],
      None,
    );
    case(
      "***foo***",
      None,
      &[
        (0, 1, M),
        (1, 3, e | M),
        (3, 6, e | s),
        (6, 8, e | M),
        (8, 9, M),
      ],
      None,
    );
    case("foo_bar_baz * qux*", None, &[], None);
    case("\\*foo*", None, &[(0, 1, M)], None);
    case(
      "~~foo~~ ~bar~",
      None,
      &[(0, 2, M), (2, 5, Style::STRIKE), (5, 7, M)],
      None,
    );
    case(
      "``foo`bar`` `baz",
      None,
      &[
        (0, 2, Style::CODE | M),
        (2, 9, Style::CODE),
        (9, 11, Style::CODE | M),
      ],
      None,
    );
    case(
      "[foo](bar(baz))",
      None,
      &[
        (0, 1, M),
        (1, 4, Style::LINK),
        (4, 6, M),
        (6, 14, Style::URL),
        (14, 15, M),
      ],
      None,
    );
    case("[foo] (bar)", None, &[], None);
    case(
      "[[foo]]",
      None,
      &[(0, 2, M), (2, 5, Style::LINK), (5, 7, M)],
      None,
    );
    case(
      "https://foo.bar. xhttp://baz",
      None,
      &[(0, 15, Style::LINK)],
      None,
    );
  }
}
