#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Query(Vec<char>);

impl Query {
  const START: u32 = 8;
  const STREAK: u32 = 4;

  pub fn is_empty(&self) -> bool {
    self.0.is_empty()
  }

  pub fn new(text: &str) -> Self {
    Self(
      text
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect(),
    )
  }

  pub fn score(&self, candidate: &str) -> Option<u32> {
    let mut score = 0;

    let mut wanted = self.0.iter().copied().peekable();

    let mut previous = None::<char>;

    let mut streak = false;

    for c in candidate.chars() {
      let Some(want) = wanted.peek().copied() else {
        break;
      };

      if c.to_lowercase().next() == Some(want) {
        score += 1;

        if previous.is_none_or(|previous| !previous.is_alphanumeric()) {
          score += Self::START;
        }

        if streak {
          score += Self::STREAK;
        }

        streak = true;

        wanted.next();
      } else {
        streak = false;
      }

      previous = Some(c);
    }

    wanted.peek().is_none().then_some(score)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn score() {
    #[track_caller]
    fn case(query: &str, candidate: &str, expected: Option<u32>) {
      assert_eq!(Query::new(query).score(candidate), expected);
    }

    case("", "foo", Some(0));
    case("fb", "foo bar", Some(18));
    case("F B", "foo bar", Some(18));
    case("oo", "Foo", Some(6));
    case("ob", "foo bar", Some(10));
    case("baz", "foo bar", None);
  }
}
