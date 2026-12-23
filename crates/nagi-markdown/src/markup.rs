use super::*;

#[derive(Debug, Default)]
pub struct Markup {
  lines: Vec<Line>,
  scanner: Scanner,
  text: Vec<u8>,
}

impl Markup {
  const CHUNK: usize = 256;

  pub fn block(&self, at: usize) -> Option<Block> {
    let mut start = 0;

    let mut open = None;

    let mut found = false;

    for line in &self.lines {
      let end = start + line.len;

      let last = self.text[end - 1] != b'\n';

      let opened = open.unwrap_or(start);

      found |= at < end || (at == end && last);

      match (open, line.fence) {
        (None, None) if found => return None,
        (None, None) | (Some(_), Some(_)) => {}
        (None, Some(_)) => open = Some(start),
        (Some(_), None) if found => {
          return Some(Block {
            closed: true,
            end: end - usize::from(!last),
            start: opened,
          });
        }
        (Some(_), None) => open = None,
      }

      start = end;
    }

    open.map(|start| Block {
      closed: false,
      end: self.text.len(),
      start,
    })
  }

  pub fn blocks(&self, range: Range<usize>) -> impl Iterator<Item = Block> {
    let mut start = 0;

    let mut open = None;

    let mut blocks = Vec::new();

    for line in &self.lines {
      if open.is_none() && start >= range.end {
        break;
      }

      let end = start + line.len;

      match (open, line.fence) {
        (None, None) | (Some(_), Some(_)) => {}
        (None, Some(_)) => open = Some(start),
        (Some(opened), None) => {
          let end = end - usize::from(self.text[end - 1] == b'\n');

          if end >= range.start {
            blocks.push(Block {
              closed: true,
              end,
              start: opened,
            });
          }

          open = None;
        }
      }

      start = end;
    }

    blocks
      .into_iter()
      .chain(open.filter(|start| *start < range.end).map(|start| Block {
        closed: false,
        end: self.text.len(),
        start,
      }))
  }

  pub fn matches(&self, text: &str) -> bool {
    self.text == text.as_bytes()
  }

  pub fn new(text: &str) -> Self {
    let mut markup = Self::default();
    markup.update(text);
    markup
  }

  fn prefix(a: &[u8], b: &[u8]) -> usize {
    let len = a.len().min(b.len());

    let mut at = 0;

    while at + Self::CHUNK <= len
      && a[at..at + Self::CHUNK] == b[at..at + Self::CHUNK]
    {
      at += Self::CHUNK;
    }

    at + a[at..len]
      .iter()
      .zip(&b[at..len])
      .take_while(|(a, b)| a == b)
      .count()
  }

  pub fn runs(&self, range: Range<usize>) -> impl Iterator<Item = Run> + '_ {
    self
      .lines
      .iter()
      .scan(0, |offset, line| {
        let start = *offset;
        *offset += line.len;
        Some((start, line))
      })
      .skip_while(move |(offset, line)| offset + line.len <= range.start)
      .take_while(move |(offset, _)| *offset < range.end)
      .flat_map(|(offset, line)| {
        line.runs.iter().map(move |run| Run {
          end: offset + run.end,
          start: offset + run.start,
          style: run.style,
        })
      })
  }

  fn suffix(a: &[u8], b: &[u8]) -> usize {
    let len = a.len().min(b.len());

    let mut at = 0;

    while at + Self::CHUNK <= len
      && a[a.len() - at - Self::CHUNK..a.len() - at]
        == b[b.len() - at - Self::CHUNK..b.len() - at]
    {
      at += Self::CHUNK;
    }

    at + a[a.len() - len..a.len() - at]
      .iter()
      .rev()
      .zip(b[b.len() - len..b.len() - at].iter().rev())
      .take_while(|(a, b)| a == b)
      .count()
  }

  pub fn update(&mut self, text: &str) -> bool {
    let old = self.text.as_slice();
    let new = text.as_bytes();

    let prefix = Self::prefix(old, new);

    if prefix == old.len() && prefix == new.len() {
      return false;
    }

    let suffix = Self::suffix(&old[prefix..], &new[prefix..]);

    let changed = new.len() - suffix;

    let stale = prefix..old.len() - suffix;

    let mut first = 0;
    let mut start = 0;

    while first < self.lines.len() {
      let end = start + self.lines[first].len;

      if prefix < end || (prefix == end && old[end - 1] != b'\n') {
        break;
      }

      first += 1;
      start = end;
    }

    let mut fence = first
      .checked_sub(1)
      .and_then(|previous| self.lines[previous].fence);

    let mut last = first;

    let mut boundary = start + self.lines.get(first).map_or(0, |line| line.len);

    let mut offset = start;

    let mut scanned = Vec::new();

    let stop = loop {
      if offset == new.len() {
        break self.lines.len();
      }

      let end = new[offset..]
        .iter()
        .position(|byte| *byte == b'\n')
        .map_or(new.len(), |newline| offset + newline + 1);

      let line = self.scanner.line(&text[offset..end], fence);

      fence = line.fence;
      offset = end;

      scanned.push(line);

      if offset < changed {
        continue;
      }

      let target = offset + old.len() - new.len();

      while boundary < target && last + 1 < self.lines.len() {
        last += 1;
        boundary += self.lines[last].len;
      }

      if last < self.lines.len()
        && boundary == target
        && self.lines[last].fence == fence
      {
        break last + 1;
      }
    };

    self.lines.splice(first..stop, scanned);

    self
      .text
      .splice(stale, new[prefix..changed].iter().copied());

    true
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn block() {
    #[track_caller]
    fn case(text: &str, at: usize, expected: Option<Block>) {
      assert_eq!(Markup::new(text).block(at), expected);
    }

    let block = |start, end, closed| Some(Block { closed, end, start });

    case("", 0, None);
    case("foo\n```\nbar\n```\nbaz", 3, None);
    case("foo\n```\nbar\n```\nbaz", 4, block(4, 15, true));
    case("foo\n```\nbar\n```\nbaz", 9, block(4, 15, true));
    case("foo\n```\nbar\n```\nbaz", 15, block(4, 15, true));
    case("foo\n```\nbar\n```\nbaz", 16, None);
    case("```\nfoo", 7, block(0, 7, false));
    case("```\nfoo\n", 8, block(0, 8, false));
    case("```\n```\n```\n", 9, block(8, 12, false));
  }

  #[test]
  fn blocks() {
    #[track_caller]
    fn case(
      text: &str,
      range: Range<usize>,
      expected: &[(usize, usize, bool)],
    ) {
      assert_eq!(
        Markup::new(text)
          .blocks(range)
          .map(|block| (block.start, block.end, block.closed))
          .collect::<Vec<(usize, usize, bool)>>(),
        expected,
      );
    }

    let text = "foo\n```\nbar\n```\nbaz\n~~~\nqux";

    case("", 0..0, &[]);
    case(text, 0..4, &[]);
    case(text, 0..5, &[(4, 15, true)]);
    case(text, 15..16, &[(4, 15, true)]);
    case(text, 16..20, &[]);
    case(text, 0..27, &[(4, 15, true), (20, 27, false)]);
    case(text, 26..27, &[(20, 27, false)]);
  }

  #[test]
  fn runs() {
    let markup = Markup::new("foo\n# bar\n`baz`");

    assert_eq!(
      markup.runs(5..6).collect::<Vec<Run>>(),
      [
        Run {
          end: 5,
          start: 4,
          style: Style::heading(1) | Style::MARKER,
        },
        Run {
          end: 9,
          start: 5,
          style: Style::heading(1),
        },
      ],
    );

    assert_eq!(
      markup.runs(0..15).collect::<Vec<Run>>(),
      [
        Run {
          end: 5,
          start: 4,
          style: Style::heading(1) | Style::MARKER,
        },
        Run {
          end: 9,
          start: 5,
          style: Style::heading(1),
        },
        Run {
          end: 11,
          start: 10,
          style: Style::MARKER,
        },
        Run {
          end: 14,
          start: 11,
          style: Style::CODE,
        },
        Run {
          end: 15,
          start: 14,
          style: Style::MARKER,
        },
      ],
    );
  }

  #[test]
  fn update() {
    const TOKENS: &[&str] = &[
      "foo", " ", "\n", "\n", "*", "_", "`", "```", "#", "> ", "- ", "[", "](",
      ")", "~~", "é",
    ];

    let mut seed = 1u64;

    let mut next = |bound: usize| {
      seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);

      usize::try_from(seed >> 33).unwrap() % bound
    };

    let mut markup = Markup::default();

    let mut text = String::new();

    for _ in 0..2000 {
      let boundaries = text
        .char_indices()
        .map(|(index, _)| index)
        .chain([text.len()])
        .collect::<Vec<usize>>();

      let start = boundaries[next(boundaries.len())];

      if next(3) == 0 {
        let reach = start + next(6);

        let end = boundaries
          .iter()
          .copied()
          .find(|boundary| *boundary >= reach)
          .unwrap_or(text.len());

        text.replace_range(start..end, "");
      } else {
        text.insert_str(start, TOKENS[next(TOKENS.len())]);
      }

      let changed = markup.text != text.as_bytes();

      assert_eq!(markup.update(&text), changed);
      assert!(markup.matches(&text));
      assert_eq!(markup.lines, Markup::new(&text).lines, "{text:?}");
    }
  }
}
