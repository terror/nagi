use super::*;

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct Style(u16);

impl Style {
  pub const CODE: Self = Self(1 << 0);
  pub const CODE_BLOCK: Self = Self(1 << 1);
  pub const EMPHASIS: Self = Self(1 << 2);
  const HEADING: u32 = 12;
  pub const LINK: Self = Self(1 << 3);
  pub const MARKER: Self = Self(1 << 4);
  pub const QUOTE: Self = Self(1 << 5);
  pub const RULE: Self = Self(1 << 6);
  pub const STRIKE: Self = Self(1 << 7);
  pub const STRONG: Self = Self(1 << 8);
  pub const URL: Self = Self(1 << 9);

  pub fn contains(self, other: Self) -> bool {
    self.0 & other.0 == other.0
  }

  pub fn heading(level: u8) -> Self {
    Self(u16::from(level.min(6)) << Self::HEADING)
  }

  pub fn is_empty(self) -> bool {
    self.0 == 0
  }

  pub fn level(self) -> u8 {
    u8::try_from(self.0 >> Self::HEADING).unwrap()
  }
}

impl BitOr for Style {
  type Output = Self;

  fn bitor(self, other: Self) -> Self {
    Self(self.0 | other.0)
  }
}

impl BitOrAssign for Style {
  fn bitor_assign(&mut self, other: Self) {
    self.0 |= other.0;
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn level() {
    #[track_caller]
    fn case(style: Style, expected: u8) {
      assert_eq!(style.level(), expected);
    }

    case(Style::STRONG, 0);
    case(Style::heading(1), 1);
    case(Style::heading(6) | Style::EMPHASIS, 6);
    case(Style::heading(7), 6);
  }
}
