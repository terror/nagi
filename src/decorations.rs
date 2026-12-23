use super::*;

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Decorations {
  pub(crate) fills: Vec<LineFill>,
  pub(crate) spans: Vec<Span>,
  pub(crate) strikes: Vec<TextDecoration>,
}

impl Decorations {
  fn fill(start: usize, end: usize, palette: &Palette) -> LineFill {
    LineFill::new(start, end).bg(palette.code).radius(6.0)
  }

  pub(crate) fn new(
    markup: &Markup,
    window: Range<usize>,
    palette: &Palette,
    lit: Option<Range<usize>>,
    size: f32,
    tints: &[(Range<usize>, Tint)],
  ) -> Self {
    let mut fills = Vec::new();

    let mut spans = Vec::new();

    let mut strikes = Vec::new();

    let mut block = None::<(usize, usize)>;

    let mut inked = lit.as_ref().map_or(0, |lit| lit.start);

    let mut piece = |start: usize,
                     end: usize,
                     style: Style,
                     color: Option<Color>,
                     tint: Option<Tint>| {
      let level = usize::from(style.level());

      let code = style.contains(Style::CODE);

      let color = match tint {
        None | Some(Tint::Keyword) => color,
        Some(Tint::Comment) => Some(palette.marker),
        Some(Tint::Literal) => Some(palette.accent),
        Some(Tint::Punctuation) => Some(palette.muted),
      };

      let color = match &lit {
        None => color,
        Some(lit) => {
          let reach = start.min(lit.end);

          if inked < reach {
            spans.push(Span::new(inked, reach).color(palette.ink));

            inked = reach;
          }

          if start >= lit.start && end <= lit.end {
            inked = end;
            Some(color.unwrap_or(palette.ink))
          } else {
            None
          }
        }
      };

      spans.push(Span {
        bg: code.then_some(palette.code),
        bg_pad: if code { 2.0 } else { 0.0 },
        color,
        italic: style.contains(Style::EMPHASIS),
        mono: code || style.contains(Style::CODE_BLOCK),
        size: (level > 0).then(|| typography::heading(level, size)),
        weight: (level > 0
          || style.contains(Style::STRONG)
          || tint == Some(Tint::Keyword))
        .then_some(typography::STRONG),
        ..Span::new(start, end)
      });
    };

    for run in markup.runs(window) {
      let style = run.style;

      let marked = style.contains(Style::MARKER) || style.contains(Style::RULE);

      let color = if marked {
        Some(palette.marker)
      } else if style.contains(Style::LINK) {
        Some(palette.accent)
      } else if style.contains(Style::QUOTE)
        || style.contains(Style::STRIKE)
        || style.contains(Style::URL)
      {
        Some(palette.muted)
      } else {
        None
      };

      let first = if style.contains(Style::CODE_BLOCK) && !marked {
        tints.partition_point(|(range, _)| range.end <= run.start)
      } else {
        tints.len()
      };

      let mut at = run.start;

      for (range, tint) in tints[first..]
        .iter()
        .take_while(|(range, _)| range.start < run.end)
      {
        let start = range.start.max(at);

        if at < start {
          piece(at, start, style, color, None);
        }

        at = range.end.min(run.end);

        piece(start, at, style, color, Some(*tint));
      }

      if at < run.end {
        piece(at, run.end, style, color, None);
      }

      if style.contains(Style::STRIKE) {
        strikes.push(
          TextDecoration::strikethrough(run.start..run.end)
            .color(palette.muted),
        );
      }

      if style.contains(Style::CODE_BLOCK) {
        block = match block {
          Some((start, end)) if run.start <= end + 1 => Some((start, run.end)),
          Some((start, end)) => {
            fills.push(Self::fill(start, end, palette));
            Some((run.start, run.end))
          }
          None => Some((run.start, run.end)),
        };
      }
    }

    if let Some((start, end)) = block {
      fills.push(Self::fill(start, end, palette));
    }

    if let Some(lit) = lit
      && inked < lit.end
    {
      spans.push(Span::new(inked, lit.end).color(palette.ink));
    }

    Self {
      fills,
      spans,
      strikes,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn new() {
    let palette = Palette::new(false);

    let marker = |start, end| Span::new(start, end).color(palette.marker);

    assert_eq!(
      Decorations::new(
        &Markup::new("# foo\n~~bar~~\n```\nbaz\n```\n`a` *b* [c](d)"),
        0..40,
        &palette,
        None,
        17.0,
        &[(18..19, Tint::Keyword), (19..21, Tint::Literal)],
      ),
      Decorations {
        fills: vec![LineFill::new(14, 25).bg(palette.code).radius(6.0)],
        spans: vec![
          marker(0, 1).size(27.0).weight(650.0),
          Span::new(1, 5).size(27.0).weight(650.0),
          marker(6, 8),
          Span::new(8, 11).color(palette.muted),
          marker(11, 13),
          marker(14, 17).mono(),
          Span::new(18, 19).mono().weight(650.0),
          Span::new(19, 21).mono().color(palette.accent),
          marker(22, 25).mono(),
          marker(26, 27),
          Span::new(27, 28).mono().bg(palette.code, 2.0),
          marker(28, 29),
          marker(30, 31),
          Span::new(31, 32).italic(),
          marker(32, 33),
          marker(34, 35),
          Span::new(35, 36).color(palette.accent),
          marker(36, 38),
          Span::new(38, 39).color(palette.muted),
          marker(39, 40),
        ],
        strikes: vec![
          TextDecoration::strikethrough(8..11).color(palette.muted),
        ],
      },
    );

    assert_eq!(
      Decorations::new(
        &Markup::new("*a*\n\nb *c* d\n\n*e*"),
        0..19,
        &palette,
        Some(5..12),
        17.0,
        &[],
      )
      .spans,
      [
        Span::new(0, 1),
        Span::new(1, 2).italic(),
        Span::new(2, 3),
        Span::new(5, 7).color(palette.ink),
        marker(7, 8),
        Span::new(8, 9).italic().color(palette.ink),
        marker(9, 10),
        Span::new(10, 12).color(palette.ink),
        Span::new(14, 15),
        Span::new(15, 16).italic(),
        Span::new(16, 17),
      ],
    );
  }
}
