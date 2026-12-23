use super::*;

pub(crate) struct Switcher {
  pub(crate) armed: bool,
  pub(crate) edit: TextEdit,
  pub(crate) entries: Vec<Entry>,
  pub(crate) open: bool,
  pub(crate) renaming: bool,
  pub(crate) selected: usize,
}

impl Switcher {
  const LIMIT: usize = 8;

  pub(crate) fn name(&self) -> Option<Name> {
    self.edit.text.parse().ok()
  }

  pub(crate) fn new() -> Self {
    Self {
      armed: false,
      edit: TextEdit::new(""),
      entries: Vec::new(),
      open: false,
      renaming: false,
      selected: 0,
    }
  }

  pub(crate) fn next(&mut self) {
    self.armed = false;

    if !self.entries.is_empty() {
      self.selected = (self.selected + 1) % self.entries.len();
    }
  }

  pub(crate) fn previous(&mut self) {
    self.armed = false;

    if !self.entries.is_empty() {
      self.selected =
        (self.selected + self.entries.len() - 1) % self.entries.len();
    }
  }

  pub(crate) fn rename(&mut self, name: &Name) {
    self.armed = false;
    self.edit = TextEdit::new(name.as_str());
    self.edit.anchor = 0;
    self.edit.focused = true;
    self.entries.clear();
    self.open = true;
    self.renaming = true;
  }

  pub(crate) fn search(&mut self, library: &Library, current: Option<&Name>) {
    if self.renaming {
      return;
    }

    self.armed = false;

    let query = Query::new(&self.edit.text);

    let create = self
      .name()
      .filter(|name| !library.contains(name))
      .map(Entry::Create);

    self.entries = library
      .search(&query)
      .into_iter()
      .filter(|note| !query.is_empty() || Some(&note.name) != current)
      .take(Self::LIMIT)
      .map(|note| Entry::Note(note.name.clone()))
      .chain(
        Command::ALL
          .into_iter()
          .filter(|command| command.matches(&self.edit.text))
          .map(Entry::Command),
      )
      .chain(create)
      .collect();

    self.selected = 0;
  }

  pub(crate) fn show(&mut self, library: &Library, current: Option<&Name>) {
    self.edit = TextEdit::new("");
    self.edit.focused = true;
    self.open = true;
    self.renaming = false;
    self.search(library, current);
  }
}
