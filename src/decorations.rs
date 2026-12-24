use super::*;

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Decorations {
  pub(crate) spans: Vec<Span>,
  pub(crate) strikes: Vec<TextDecoration>,
}

impl Decorations {
  pub(crate) fn new(
    markup: &Markup,
    window: Range<usize>,
    palette: &Palette,
    lit: Option<Range<usize>>,
    size: f32,
  ) -> Self {
    let mut decorations = Self::default();

    let mut inked = lit.as_ref().map_or(0, |lit| lit.start);

    for run in markup.runs(window) {
      let style = run.style;

      let level = usize::from(style.level());

      let code = style.contains(Style::CODE);

      let color =
        if style.contains(Style::MARKER) || style.contains(Style::RULE) {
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

      let color = match &lit {
        None => color,
        Some(lit) => {
          let reach = run.start.min(lit.end);

          if inked < reach {
            decorations
              .spans
              .push(Span::new(inked, reach).color(palette.ink));

            inked = reach;
          }

          if run.start >= lit.start && run.end <= lit.end {
            inked = run.end;
            Some(color.unwrap_or(palette.ink))
          } else {
            None
          }
        }
      };

      decorations.spans.push(Span {
        bg: code.then_some(palette.code),
        color,
        italic: style.contains(Style::EMPHASIS),
        mono: code || style.contains(Style::CODE_BLOCK),
        size: (level > 0).then(|| typography::heading(level, size)),
        weight: (level > 0 || style.contains(Style::STRONG))
          .then_some(typography::STRONG),
        ..Span::new(run.start, run.end)
      });

      if style.contains(Style::STRIKE) {
        decorations.strikes.push(
          TextDecoration::strikethrough(run.start..run.end)
            .color(palette.muted),
        );
      }
    }

    if let Some(lit) = lit
      && inked < lit.end
    {
      decorations
        .spans
        .push(Span::new(inked, lit.end).color(palette.ink));
    }

    decorations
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
      ),
      Decorations {
        spans: vec![
          marker(0, 1).size(27.0).weight(650.0),
          Span::new(1, 5).size(27.0).weight(650.0),
          marker(6, 8),
          Span::new(8, 11).color(palette.muted),
          marker(11, 13),
          marker(14, 17).mono(),
          Span::new(18, 21).mono(),
          marker(22, 25).mono(),
          marker(26, 27).mono().bg(palette.code, 0.0),
          Span::new(27, 28).mono().bg(palette.code, 0.0),
          marker(28, 29).mono().bg(palette.code, 0.0),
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
