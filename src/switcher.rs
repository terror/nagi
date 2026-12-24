use super::*;

pub(crate) struct Switcher {
  pub(crate) armed: bool,
  pub(crate) edit: TextEdit,
  pub(crate) entries: Vec<Entry>,
  hits: Vec<Hit>,
  pub(crate) open: bool,
  pub(crate) renaming: bool,
  pub(crate) selected: usize,
}

impl Switcher {
  pub(crate) const HITS: usize = 6;
  const LIMIT: usize = 8;
  const WANTED: usize = 2;

  pub(crate) fn found(
    &mut self,
    hits: Vec<Hit>,
    library: &Library,
    current: Option<&Name>,
  ) {
    self.hits = hits;

    self.refresh(library, current);
  }

  fn list(&mut self, library: &Library, current: Option<&Name>) {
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
      .chain(self.hits.iter().cloned().map(Entry::Hit))
      .chain(create)
      .collect();
  }

  pub(crate) fn name(&self) -> Option<Name> {
    self.edit.text.parse().ok()
  }

  pub(crate) fn new() -> Self {
    Self {
      armed: false,
      edit: TextEdit::new(""),
      entries: Vec::new(),
      hits: Vec::new(),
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

  pub(crate) fn refresh(&mut self, library: &Library, current: Option<&Name>) {
    if self.renaming {
      return;
    }

    let selected = self.entries.get(self.selected).cloned();

    self.list(library, current);

    let kept = self
      .entries
      .iter()
      .position(|entry| Some(entry) == selected.as_ref());

    self.armed &= kept.is_some();

    if self.selected > 0 {
      self.selected = kept.unwrap_or_default();
    } else {
      self.armed &= kept == Some(0);
    }
  }

  pub(crate) fn rename(&mut self, name: &Name) {
    self.armed = false;
    self.edit = TextEdit::new(name.as_str());
    self.edit.anchor = 0;
    self.edit.focused = true;
    self.entries.clear();
    self.hits.clear();
    self.open = true;
    self.renaming = true;
  }

  pub(crate) fn search(&mut self, library: &Library, current: Option<&Name>) {
    if self.renaming {
      return;
    }

    self.armed = false;

    if self.wanted().is_none() {
      self.hits.clear();
    }

    self.list(library, current);

    self.selected = 0;
  }

  pub(crate) fn show(&mut self, library: &Library, current: Option<&Name>) {
    self.edit = TextEdit::new("");
    self.edit.focused = true;
    self.open = true;
    self.renaming = false;
    self.search(library, current);
  }

  pub(crate) fn wanted(&self) -> Option<&str> {
    let text = self.edit.text.trim();

    (!self.renaming && text.len() >= Self::WANTED).then_some(text)
  }
}
