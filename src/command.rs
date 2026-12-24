#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Command {
  Count,
  Find,
  Focus,
  New,
  Rename,
  Settings,
  Today,
}

impl Command {
  pub(crate) const ALL: [Self; 7] = [
    Self::New,
    Self::Today,
    Self::Find,
    Self::Rename,
    Self::Focus,
    Self::Count,
    Self::Settings,
  ];

  pub(crate) fn keys(self) -> &'static str {
    match self {
      Self::Count => "⌘I",
      Self::Find => "⌘F",
      Self::Focus => "⌘D",
      Self::New => "⌘N",
      Self::Rename => "⌘R",
      Self::Settings => "⌘,",
      Self::Today => "⌘T",
    }
  }

  pub(crate) fn matches(self, text: &str) -> bool {
    let title = self.title().to_lowercase();

    text.to_lowercase().split_whitespace().all(|wanted| {
      title
        .split_whitespace()
        .any(|word| word.starts_with(wanted))
    })
  }

  pub(crate) fn title(self) -> &'static str {
    match self {
      Self::Count => "Word count",
      Self::Find => "Find in note",
      Self::Focus => "Focus mode",
      Self::New => "New note",
      Self::Rename => "Rename note",
      Self::Settings => "Settings",
      Self::Today => "Today's note",
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn matches() {
    #[track_caller]
    fn case(text: &str, expected: &[Command]) {
      assert_eq!(
        Command::ALL
          .into_iter()
          .filter(|command| command.matches(text))
          .collect::<Vec<Command>>(),
        expected,
      );
    }

    case("", &Command::ALL);
    case(
      "no",
      &[Command::New, Command::Today, Command::Find, Command::Rename],
    );
    case("FO", &[Command::Focus]);
    case("note re", &[Command::Rename]);
    case("ote", &[]);
  }
}
