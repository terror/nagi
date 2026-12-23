use super::*;

pub(crate) struct Document {
  pub(crate) dirty: bool,
  pub(crate) due: f64,
  pub(crate) edit: TextEdit,
  pub(crate) markup: Markup,
  pub(crate) name: Option<Name>,
  pub(crate) provisional: bool,
}

impl Document {
  pub(crate) fn decorations(&self, palette: &Palette) -> Decorations {
    if self.markup.matches(&self.edit.text) {
      Decorations::new(&self.markup, palette)
    } else {
      Decorations::default()
    }
  }

  pub(crate) fn edited(&mut self, due: f64) {
    self.markup.update(&self.edit.text);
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
}
