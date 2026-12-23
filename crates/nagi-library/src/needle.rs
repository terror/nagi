use super::*;

pub struct Needle {
  ascii: bool,
  folded: Vec<char>,
  text: String,
}

impl Needle {
  pub fn find(&self, haystack: &str, from: usize) -> Option<Range<usize>> {
    if self.folded.is_empty() {
      return None;
    }

    if self.ascii {
      let needle = self.text.as_bytes();

      return haystack
        .as_bytes()
        .get(from..)?
        .windows(needle.len())
        .position(|window| window.eq_ignore_ascii_case(needle))
        .map(|at| from + at..from + at + needle.len());
    }

    haystack.get(from..)?.char_indices().find_map(|(start, _)| {
      let mut wanted = self.folded.iter();

      for (offset, c) in haystack[from + start..].char_indices() {
        for folded in c.to_lowercase() {
          if wanted.next() != Some(&folded) {
            return None;
          }
        }

        if wanted.len() == 0 {
          return Some(from + start..from + start + offset + c.len_utf8());
        }
      }

      None
    })
  }

  pub fn new(text: &str) -> Self {
    Self {
      ascii: text.is_ascii(),
      folded: text.chars().flat_map(char::to_lowercase).collect(),
      text: text.into(),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn find() {
    #[track_caller]
    fn case(
      needle: &str,
      haystack: &str,
      from: usize,
      expected: Option<(usize, usize)>,
    ) {
      assert_eq!(
        Needle::new(needle)
          .find(haystack, from)
          .map(|found| (found.start, found.end)),
        expected,
      );
    }

    case("", "foo", 0, None);
    case("foo", "a FOO foo", 0, Some((2, 5)));
    case("foo", "a FOO foo", 3, Some((6, 9)));
    case("bar", "foo", 0, None);
    case("é", "a É é", 0, Some((2, 4)));
    case("ÉT", "été", 0, Some((0, 3)));
    case("straße", "STRASSE Straße", 0, Some((8, 15)));
    case("i", "İ", 0, None);
  }
}
