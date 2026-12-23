use super::*;

pub(crate) struct Document {
  pub(crate) attention: usize,
  pub(crate) dirty: bool,
  pub(crate) due: f64,
  pub(crate) edit: TextEdit,
  pub(crate) markup: Markup,
  pub(crate) name: Option<Name>,
  pub(crate) provisional: bool,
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

  pub(crate) fn decorations(&self, palette: &Palette) -> Decorations {
    if self.markup.matches(&self.edit.text) {
      Decorations::new(&self.markup, self.window(), palette)
    } else {
      Decorations::default()
    }
  }

  pub(crate) fn edited(&mut self, due: f64) {
    self.markup.update(&self.edit.text);
    self.attend(self.edit.focus);
    self.dirty = true;
    self.due = due;
  }

  pub(crate) fn new(name: Option<Name>, text: String) -> Self {
    let markup = Markup::new(&text);

    let end = text.len();

    let mut edit = TextEdit::new(text).with_return_inserts_newline(true);

    edit.set_caret(end);

    edit.focused = true;

    let provisional = name.is_none();

    Self {
      attention: end,
      dirty: false,
      due: 0.0,
      edit,
      markup,
      name,
      provisional,
    }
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
