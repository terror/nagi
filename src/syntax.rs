use super::*;

pub(crate) struct Syntax {
  pub(crate) blocks: Vec<Range<usize>>,
  cache: Vec<Lexed>,
  pub(crate) center: usize,
  pub(crate) coded: bool,
  pub(crate) diagrams: Vec<Diagram>,
  highlighter: Highlighter,
  pub(crate) tints: Vec<(Range<usize>, Tint)>,
}

impl Syntax {
  const DIAGRAM: &str = "mermaid";
  const DIAGRAMS: usize = 16;
  const LIMIT: usize = 8 << 10;
  const RADIUS: usize = 6 << 10;
  pub(crate) const SLACK: usize = 2 << 10;

  pub(crate) fn draw(&mut self, text: &str) {
    for Diagram { range, source } in &mut self.diagrams {
      if text[range.clone()] != *source {
        *source = text[range.clone()].into();
      }
    }
  }

  fn lex(&mut self, lang: Lang, code: &str) -> Vec<(Range<usize>, Tint)> {
    let mut tints = Vec::<(Range<usize>, Tint)>::new();

    for (range, token) in self.highlighter.highlight(lang, code) {
      let Some(tint) = Tint::new(token) else {
        continue;
      };

      match tints.last_mut() {
        Some((last, previous))
          if *previous == tint && last.end == range.start =>
        {
          last.end = range.end;
        }
        _ => tints.push((range, tint)),
      }
    }

    tints
  }

  pub(crate) fn new() -> Self {
    Self {
      blocks: Vec::new(),
      cache: Vec::new(),
      center: 0,
      coded: false,
      diagrams: Vec::new(),
      highlighter: Highlighter::new(),
      tints: Vec::new(),
    }
  }

  pub(crate) fn update(
    &mut self,
    markup: &Markup,
    text: &str,
    window: Range<usize>,
    center: usize,
  ) {
    let near = center.saturating_sub(Self::RADIUS).max(window.start)
      ..(center + Self::RADIUS).min(window.end);

    let mut cache = Vec::new();

    let mut drawn = mem::take(&mut self.diagrams);

    self.blocks.clear();
    self.center = center;
    self.tints.clear();

    for block in markup.blocks(window.clone()) {
      self
        .blocks
        .push(block.start.max(window.start)..block.end.min(window.end));

      let Some(open) = text[block.start..block.end].find('\n') else {
        continue;
      };

      let start = block.start + open + 1;

      let end = if block.closed {
        text[..block.end].rfind('\n').map_or(start, |end| end + 1)
      } else {
        block.end
      };

      if !(1..=Self::LIMIT).contains(&(end - start)) {
        continue;
      }

      let Some(info) = text[block.start..start]
        .trim_start_matches(' ')
        .trim_start_matches(['`', '~'])
        .split_whitespace()
        .next()
        .map(str::to_ascii_lowercase)
      else {
        continue;
      };

      if info == Self::DIAGRAM
        && block.closed
        && self.diagrams.len() < Self::DIAGRAMS
      {
        let held = drawn
          .iter()
          .position(|diagram| diagram.range.start == start)
          .filter(|_| (start..=end).contains(&center));

        self.diagrams.push(Diagram {
          range: start..end,
          source: match held {
            None => text[start..end].into(),
            Some(held) => drawn.swap_remove(held).source,
          },
        });
      }

      if block.end <= near.start || block.start >= near.end {
        continue;
      }

      let Some(lang) = Lang::from_name(&info) else {
        continue;
      };

      let code = &text[start..end];

      let cached = self
        .cache
        .iter()
        .position(|lexed| lexed.lang == lang && lexed.code == code);

      let lexed = match cached {
        None => Lexed {
          code: code.into(),
          lang,
          tints: self.lex(lang, code),
        },
        Some(cached) => self.cache.swap_remove(cached),
      };

      self.tints.extend(
        lexed
          .tints
          .iter()
          .map(|(range, tint)| (start + range.start..start + range.end, *tint))
          .filter(|(range, _)| {
            range.start < near.end && range.end > near.start
          }),
      );

      cache.push(lexed);
    }

    self.cache = cache;
    self.coded = !self.blocks.is_empty();
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn update() {
    #[track_caller]
    fn case(text: &str, expected: &[(Range<usize>, Tint)]) {
      let mut syntax = Syntax::new();

      syntax.update(&Markup::new(text), text, 0..text.len(), 0);

      assert_eq!(syntax.tints, expected);
    }

    case("```\nlet a = 1;\n```", &[]);
    case("```foo\nlet a = 1;\n```", &[]);
    case("```rust\n```", &[]);
    case(
      "```rust\nlet a = 1; // b\n```\n~~~ RS\n\"c\"",
      &[
        (8..12, Tint::Keyword),
        (14..16, Tint::Punctuation),
        (16..17, Tint::Literal),
        (17..19, Tint::Punctuation),
        (19..23, Tint::Comment),
        (35..38, Tint::Literal),
      ],
    );
  }
}
