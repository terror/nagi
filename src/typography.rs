use super::*;

pub(crate) const CAPTION: TextStyle = TextStyle::new(12.5, 400.0).lh(16.0);

pub(crate) const FAMILIES: (&str, &str) =
  ("Atkinson Hyperlegible Next", "Atkinson Hyperlegible Mono");

pub(crate) const FIELD: TextStyle = TextStyle::new(16.0, 400.0).lh(24.0);

pub(crate) const FONTS: &[&[u8]] = &[
  include_bytes!("../assets/fonts/AtkinsonHyperlegibleNext.ttf"),
  include_bytes!("../assets/fonts/AtkinsonHyperlegibleNext-Italic.ttf"),
  include_bytes!("../assets/fonts/AtkinsonHyperlegibleMono.ttf"),
];

const HEADINGS: [f32; 7] = [17.0, 27.0, 22.0, 19.0, 17.0, 17.0, 17.0];

pub(crate) const ROW: TextStyle = TextStyle::new(14.5, 400.0).lh(20.0);

pub(crate) const STRONG: f32 = 650.0;

pub(crate) fn heading(level: usize, size: f32) -> f32 {
  (HEADINGS[level] * size / HEADINGS[0]).round()
}
