use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Parse {
  Action {
    action: Action,
    count: Option<usize>,
  },
  Pending,
  Unknown,
}

impl Parse {
  const LIMIT: usize = 9999;

  fn action(chars: &mut Peekable<Chars>, visual: bool) -> Result<Self, Self> {
    let count = Self::count(chars);

    let c = Self::next(chars)?;

    let operator = match c {
      '<' => Some(Operator::Outdent),
      '>' => Some(Operator::Indent),
      'c' => Some(Operator::Change),
      'd' => Some(Operator::Delete),
      'g' => match Self::peek(chars)? {
        'U' => Some(Operator::Upper),
        'u' => Some(Operator::Lower),
        '~' => Some(Operator::Toggle),
        _ => None,
      },
      's' | 'x' | 'U' | 'u' | '~' if visual => Some(match c {
        'U' => Operator::Upper,
        's' => Operator::Change,
        'u' => Operator::Lower,
        'x' => Operator::Delete,
        _ => Operator::Toggle,
      }),
      'y' => Some(Operator::Yank),
      _ => None,
    };

    if let Some(operator) = operator {
      let twin = if c == 'g' { Self::next(chars)? } else { c };

      if visual {
        return Ok(Self::Action {
          action: Action::Operate(operator, Target::Selection),
          count,
        });
      }

      let inner = Self::count(chars);

      let target = match Self::next(chars)? {
        c if c == twin => Target::Lines,
        c @ ('a' | 'i') => Target::Object {
          around: c == 'a',
          object: Object::new(Self::next(chars)?).ok_or(Self::Unknown)?,
        },
        c => Target::Motion(Self::motion(c, chars)?),
      };

      let count = match (count, inner) {
        (None, None) => None,
        (outer, inner) => {
          Some((outer.unwrap_or(1) * inner.unwrap_or(1)).min(Self::LIMIT))
        }
      };

      return Ok(Self::Action {
        action: Action::Operate(operator, target),
        count,
      });
    }

    let line =
      |operator| Action::Operate(operator, Target::Motion(Motion::LineEnd));

    let character =
      |operator, motion| Action::Operate(operator, Target::Motion(motion));

    let action = match c {
      '#' => Action::Hunt {
        back: true,
        word: true,
      },
      '*' => Action::Hunt {
        back: false,
        word: true,
      },
      '.' if !visual => Action::Repeat,
      '/' => Action::Seek,
      'J' => Action::Join,
      'N' => Action::Hunt {
        back: true,
        word: false,
      },
      'P' => Action::Paste { before: true },
      'V' => Action::Select { lines: true },
      'a' | 'i' if visual => Action::Cover {
        around: c == 'a',
        object: Object::new(Self::next(chars)?).ok_or(Self::Unknown)?,
      },
      'n' => Action::Hunt {
        back: false,
        word: false,
      },
      'o' if visual => Action::Flip,
      'p' => Action::Paste { before: false },
      'r' => Action::Replace(Self::next(chars)?),
      'v' => Action::Select { lines: false },
      _ if visual => Action::Move(Self::motion(c, chars)?),
      'A' => Action::Insert(Opening::End),
      'C' => line(Operator::Change),
      'D' => line(Operator::Delete),
      'I' => Action::Insert(Opening::Start),
      'O' => Action::Insert(Opening::Above),
      'S' => Action::Operate(Operator::Change, Target::Lines),
      'X' => character(Operator::Delete, Motion::Left),
      'Y' => Action::Operate(Operator::Yank, Target::Lines),
      'a' => Action::Insert(Opening::After),
      'i' => Action::Insert(Opening::Before),
      'o' => Action::Insert(Opening::Below),
      's' => character(Operator::Change, Motion::Right),
      'u' => Action::Undo,
      'x' => character(Operator::Delete, Motion::Right),
      '~' => character(Operator::Toggle, Motion::Right),
      _ => Action::Move(Self::motion(c, chars)?),
    };

    Ok(Self::Action { action, count })
  }

  fn count(chars: &mut Peekable<Chars>) -> Option<usize> {
    let mut count = None::<usize>;

    while let Some(digit) = chars
      .peek()
      .filter(|c| count.is_some() || **c != '0')
      .and_then(|c| c.to_digit(10))
    {
      chars.next();

      count = Some(
        (count.unwrap_or(0) * 10 + usize::try_from(digit).unwrap_or(0))
          .min(Self::LIMIT),
      );
    }

    count
  }

  fn motion(c: char, chars: &mut Peekable<Chars>) -> Result<Motion, Self> {
    Ok(match c {
      '$' => Motion::LineEnd,
      '%' => Motion::Match,
      ',' => Motion::Again { back: true },
      '0' => Motion::LineStart,
      ';' => Motion::Again { back: false },
      'B' | 'b' => Motion::Back { big: c == 'B' },
      'E' | 'e' => Motion::End { big: c == 'E' },
      'F' | 'T' | 'f' | 't' => Motion::Find {
        again: false,
        back: c.is_uppercase(),
        c: Self::next(chars)?,
        till: c.eq_ignore_ascii_case(&'t'),
      },
      'G' => Motion::Last,
      'W' | 'w' => Motion::Word { big: c == 'W' },
      '^' => Motion::Indent,
      'g' => match Self::next(chars)? {
        c @ ('E' | 'e') => Motion::EndBack { big: c == 'E' },
        'g' => Motion::First,
        'j' => Motion::Down,
        'k' => Motion::Up,
        _ => return Err(Self::Unknown),
      },
      'h' => Motion::Left,
      'j' => Motion::Down,
      'k' => Motion::Up,
      'l' | ' ' => Motion::Right,
      '{' => Motion::ParagraphBack,
      '}' => Motion::ParagraphForward,
      _ => return Err(Self::Unknown),
    })
  }

  pub(crate) fn new(keys: &str, visual: bool) -> Self {
    match Self::action(&mut keys.chars().peekable(), visual) {
      Err(parse) | Ok(parse) => parse,
    }
  }

  fn next(chars: &mut Peekable<Chars>) -> Result<char, Self> {
    chars.next().ok_or(Self::Pending)
  }

  fn peek(chars: &mut Peekable<Chars>) -> Result<char, Self> {
    chars.peek().copied().ok_or(Self::Pending)
  }
}
