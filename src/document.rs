use super::*;

pub(crate) struct Document {
  pub(crate) attention: usize,
  pub(crate) changes: Changes,
  pub(crate) edit: TextEdit,
  pub(crate) markup: Markup,
  pub(crate) modified: Option<SystemTime>,
  pub(crate) title: Title,
}

impl Document {
  const RADIUS: usize = 48 << 10;

  pub(crate) fn attend(&mut self, at: usize) -> bool {
    let moved = at.abs_diff(self.attention) > Self::RADIUS / 2;

    if moved {
      self.attention = at;
    }

    moved
  }

  pub(crate) fn decorations(
    &self,
    palette: &Palette,
    spotlight: bool,
    size: f32,
  ) -> Decorations {
    if self.markup.matches(&self.edit.text) {
      Decorations::new(
        &self.markup,
        self.window(),
        palette,
        spotlight.then(|| self.paragraph()),
        size,
      )
    } else {
      Decorations::default()
    }
  }

  pub(crate) fn edited(&mut self, due: f64) {
    self.markup.update(&self.edit.text);
    self.attend(self.edit.focus);
    self.changes = self.changes.edited(due);
  }

  pub(crate) fn name(&self) -> Option<&Name> {
    self.title.name()
  }

  pub(crate) fn new(title: Title, text: String) -> Self {
    let markup = Markup::new(&text);

    let end = text.len();

    let mut edit = TextEdit::new(text).with_return_inserts_newline(true);

    edit.set_caret(end);

    edit.focused = true;

    Self {
      attention: end,
      changes: Changes::Saved,
      edit,
      markup,
      modified: None,
      title,
    }
  }

  pub(crate) fn paragraph(&self) -> Range<usize> {
    let window = self.window();

    let text = self.edit.text.as_bytes();

    let at = self.edit.focus.clamp(window.start, window.end);

    let before = &text[window.start..at];

    let after = &text[at..window.end];

    if before.last().is_none_or(|byte| *byte == b'\n')
      && after.first().is_none_or(|byte| *byte == b'\n')
    {
      return at..at;
    }

    let start = before
      .windows(2)
      .rposition(|pair| pair == b"\n\n")
      .map_or(window.start, |index| window.start + index + 2);

    let end = after
      .windows(2)
      .position(|pair| pair == b"\n\n")
      .map_or(window.end, |index| at + index);

    start..end
  }

  pub(crate) fn replace(&mut self, text: String) {
    self.edit.replace_text(text);
    self.markup.update(&self.edit.text);
  }

  pub(crate) fn window(&self) -> Range<usize> {
    let len = self.edit.text.len();

    if !self.windowed() {
      return 0..len;
    }

    let start = self
      .attention
      .saturating_sub(Self::RADIUS)
      .min(len - 2 * Self::RADIUS);

    start..start + 2 * Self::RADIUS
  }

  pub(crate) fn windowed(&self) -> bool {
    self.edit.text.len() > 2 * Self::RADIUS
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn paragraph() {
    #[track_caller]
    fn case(text: &str, at: usize, expected: Range<usize>) {
      let mut document = Document::new(Title::Untitled, text.into());

      document.edit.set_caret(at);

      assert_eq!(document.paragraph(), expected);
    }

    case("", 0, 0..0);
    case("foo", 1, 0..3);
    case("foo\nbar\n\nbaz", 0, 0..7);
    case("foo\nbar\n\nbaz", 7, 0..7);
    case("foo\nbar\n\nbaz", 8, 8..8);
    case("foo\nbar\n\nbaz", 9, 9..12);
    case("foo\n", 4, 4..4);
  }
}
