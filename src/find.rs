use super::*;

pub(crate) struct Find {
  pub(crate) current: usize,
  pub(crate) edit: TextEdit,
  pub(crate) matches: Vec<Range<usize>>,
  pub(crate) open: bool,
}

impl Find {
  pub(crate) const CURRENT: &str = "find-current";
  pub(crate) const FIELD: &str = "find-field";
  const LIMIT: usize = 512;

  pub(crate) fn current(&self) -> Option<Range<usize>> {
    self.matches.get(self.current).cloned()
  }

  pub(crate) fn highlights(
    &self,
    window: Range<usize>,
    palette: &Palette,
  ) -> Vec<TextHighlight> {
    let Some(current) = self.current() else {
      return Vec::new();
    };

    if !self.open {
      return vec![
        TextHighlight::new(current, Color::srgba(0)).key(Self::CURRENT),
      ];
    }

    let first = self
      .matches
      .partition_point(|found| found.end <= window.start)
      .max(self.current.saturating_sub(Self::LIMIT));

    let last = self
      .matches
      .partition_point(|found| found.start < window.end)
      .min(self.current + Self::LIMIT);

    (first..last)
      .filter(|index| *index != self.current)
      .map(|index| {
        TextHighlight::new(self.matches[index].clone(), palette.selection)
          .radius(3.0)
      })
      .chain([TextHighlight::new(current, palette.found)
        .radius(3.0)
        .key(Self::CURRENT)])
      .collect()
  }

  pub(crate) fn new() -> Self {
    Self {
      current: 0,
      edit: TextEdit::new(String::new()),
      matches: Vec::new(),
      open: false,
    }
  }

  pub(crate) fn search(&mut self, text: &str, from: usize) {
    let query = self.edit.text.as_bytes();

    let text = text.as_bytes();

    self.matches.clear();

    let mut at = 0;

    while !query.is_empty()
      && let Some(window) = text.get(at..at + query.len())
    {
      if window.eq_ignore_ascii_case(query) {
        self.matches.push(at..at + query.len());
        at += query.len();
      } else {
        at += 1;
      }
    }

    let next = self.matches.partition_point(|found| found.start < from);

    self.current = if next < self.matches.len() { next } else { 0 };
  }

  pub(crate) fn status(&self) -> String {
    if self.edit.text.is_empty() {
      String::new()
    } else if self.matches.is_empty() {
      "No matches".into()
    } else {
      format!("{} of {}", self.current + 1, self.matches.len())
    }
  }

  pub(crate) fn step(&mut self, back: bool) {
    let count = self.matches.len();

    if count > 0 {
      self.current = (self.current + if back { count - 1 } else { 1 }) % count;
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn search() {
    #[track_caller]
    fn case(
      query: &str,
      text: &str,
      from: usize,
      matches: &[Range<usize>],
      status: &str,
    ) {
      let mut find = Find::new();

      find.edit.replace_text(query);

      find.search(text, from);

      assert_eq!(
        (find.matches.as_slice(), find.status().as_str()),
        (matches, status)
      );
    }

    case("", "foo", 0, &[], "");
    case("bar", "foo", 0, &[], "No matches");
    case("foo", "foo Foo é fOO", 0, &[0..3, 4..7, 11..14], "1 of 3");
    case("foo", "foo Foo é fOO", 1, &[0..3, 4..7, 11..14], "2 of 3");
    case("foo", "foo Foo é fOO", 12, &[0..3, 4..7, 11..14], "1 of 3");
    case("aa", "aaaaa", 0, &[0..2, 2..4], "1 of 2");
    case("É", "é É É", 0, &[3..5, 6..8], "1 of 2");
  }
}
