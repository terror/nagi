use super::*;

pub(crate) struct Vim {
  change: Option<Change>,
  column: Option<usize>,
  found: Option<Motion>,
  goal: Option<f32>,
  keys: String,
  mode: Mode,
  recording: Option<Recording>,
  redone: Vec<(usize, usize)>,
  register: Register,
  span: (usize, usize),
  undone: Vec<(usize, usize)>,
}

impl Vim {
  pub(crate) const CARET: &str = "vim-caret";
  const PAGE: usize = 24;

  fn act(
    &mut self,
    action: Action,
    count: Option<usize>,
    edit: &mut TextEdit,
  ) -> Response {
    let at = self.cursor(edit);

    match action {
      Action::Cover { around, object } => {
        if let Some(range) = object.find(&edit.text, at, around)
          && !range.is_empty()
        {
          self.mode = Mode::Visual {
            anchor: range.start,
            cursor: edit.text.before(range.end),
            lines: object == Object::Paragraph,
          };
        }

        Response::Handled
      }
      Action::Flip => {
        if let Mode::Visual {
          anchor,
          cursor,
          lines,
        } = self.mode
        {
          self.mode = Mode::Visual {
            anchor: cursor,
            cursor: anchor,
            lines,
          };
        }

        Response::Handled
      }
      Action::Hunt { back, word } => {
        let word = if word {
          let Some(range) =
            (Object::Word { big: false }).find(&edit.text, at, false)
          else {
            return Response::Handled;
          };

          Some(range)
        } else {
          None
        };

        Response::Hunt { back, word }
      }
      Action::Insert(opening) => self.insert(opening, at, edit),
      Action::Join => self.join(at, count, edit),
      Action::Move(motion) => self.step(motion, at, count, edit),
      Action::Operate(operator, target) => {
        self.operate(operator, target, at, count, edit)
      }
      Action::Paste { before } => self.paste(before, at, count, edit),
      Action::Redo => {
        let steps = Self::steps(&mut self.undone, edit.history_len().1);

        let before = edit.history_len().0;

        for _ in 0..steps {
          edit.redo();
        }

        self.redone.push((before, edit.history_len().0));

        self.land(edit)
      }
      Action::Repeat => self.repeat(count, edit),
      Action::Replace(c) => self.replace(c, at, count, edit),
      Action::Seek => Response::Seek,
      Action::Select { lines } => {
        self.mode = match self.mode {
          Mode::Visual { lines: current, .. } if current == lines => {
            Mode::Normal
          }
          Mode::Visual { anchor, cursor, .. } => Mode::Visual {
            anchor,
            cursor,
            lines,
          },
          Mode::Insert | Mode::Normal => Mode::Visual {
            anchor: at,
            cursor: at,
            lines,
          },
        };

        if self.mode == Mode::Normal {
          edit.set_caret(at);
        }

        Response::Handled
      }
      Action::Undo => {
        let steps = Self::steps(&mut self.redone, edit.history_len().0);

        let before = edit.history_len().1;

        for _ in 0..steps {
          edit.undo();
        }

        self.undone.push((before, edit.history_len().1));

        self.land(edit)
      }
    }
  }

  pub(crate) fn arrive(
    &mut self,
    at: Option<usize>,
    down: bool,
    edit: &mut TextEdit,
  ) {
    let from = self.cursor(edit);

    let to = match at {
      None => {
        let motion = if down { Motion::Down } else { Motion::Up };

        motion.apply(&edit.text, from, None, 0).unwrap_or(from)
      }
      Some(at) => {
        let at = edit.text.rest(at);

        if (down && at > from) || (!down && at < from) {
          at
        } else {
          from
        }
      }
    };

    self.jump(to, edit);
  }

  fn begin(&mut self, before: usize, edit: &TextEdit) {
    self.mode = Mode::Insert;

    self.recording = Some(Recording {
      before,
      len: edit.text.len(),
      start: edit.focus,
    });
  }

  pub(crate) fn cursor(&self, edit: &TextEdit) -> usize {
    if let Mode::Visual { cursor, .. } = self.mode
      && self.span == (edit.anchor, edit.focus)
    {
      return edit.text.rest(cursor);
    }

    if edit.focus > edit.anchor {
      edit.text.before(edit.focus)
    } else {
      edit.text.rest(edit.focus)
    }
  }

  fn finish(&mut self, edit: &mut TextEdit) {
    self.mode = Mode::Normal;

    if let Some(Recording { before, len, start }) = self.recording.take() {
      let text = edit
        .text
        .len()
        .checked_sub(len)
        .map(|grown| start + grown)
        .filter(|end| *end == edit.focus)
        .and_then(|end| edit.text.get(start..end))
        .map(str::to_owned);

      if let Some(change) = &mut self.change {
        change.text = text;
      }

      self.redone.push((before, edit.history_len().0));
    }

    let at = edit.focus;

    edit.set_caret(if at > edit.text.line(at).start {
      edit.text.before(at)
    } else {
      at
    });
  }

  pub(crate) fn goal(&mut self, x: f32) -> f32 {
    *self.goal.get_or_insert(x)
  }

  pub(crate) fn highlight(
    &self,
    edit: &TextEdit,
    palette: &Palette,
  ) -> TextHighlight {
    let at = self.cursor(edit);

    let end = edit.text.after(at).min(edit.text.line(at).end);

    if at < end {
      TextHighlight::new(at..end, palette.found)
        .pad(0.0)
        .radius(2.0)
        .key(Self::CARET)
    } else {
      TextHighlight::caret(at, palette.found)
        .caret_width(8.0)
        .radius(2.0)
        .key(Self::CARET)
    }
  }

  fn insert(
    &mut self,
    opening: Opening,
    at: usize,
    edit: &mut TextEdit,
  ) -> Response {
    let before = edit.history_len().0;

    let line = edit.text.line(at);

    let indent = edit.text.indent(at);

    let padding = edit.text[line.start..indent].to_owned();

    match opening {
      Opening::Above => edit.undo_group(|edit| {
        edit.set_caret(line.start);
        edit.insert(&format!("{padding}\n"));
        edit.set_caret(indent);
      }),
      Opening::After => edit.set_caret(edit.text.after(at).min(line.end)),
      Opening::Before => edit.set_caret(at),
      Opening::Below => edit.undo_group(|edit| {
        edit.set_caret(line.end);
        edit.insert(&format!("\n{padding}"));
      }),
      Opening::End => edit.set_caret(line.end),
      Opening::Start => edit.set_caret(indent),
    }

    self.begin(before, edit);

    if matches!(opening, Opening::Above | Opening::Below) {
      Response::Edited
    } else {
      Response::Handled
    }
  }

  pub(crate) fn inserting(&self) -> bool {
    self.mode == Mode::Insert
  }

  fn join(
    &mut self,
    at: usize,
    count: Option<usize>,
    edit: &mut TextEdit,
  ) -> Response {
    let (at, joins) = if let Mode::Visual { anchor, cursor, .. } = self.mode {
      let start = anchor.min(cursor);

      let breaks = edit.text[start..anchor.max(cursor)].matches('\n').count();

      (start, breaks.max(1))
    } else {
      (at, count.unwrap_or(2).max(2) - 1)
    };

    self.mode = Mode::Normal;

    edit.undo_group(|edit| {
      for _ in 0..joins {
        let line = edit.text.line(at);

        if line.end == edit.text.len() {
          break;
        }

        let next = edit.text.line(line.end + 1);

        let start = edit.text.indent(next.start);

        let glue = if line.is_empty()
          || edit.text[line.clone()].ends_with([' ', '\t'])
          || start == next.end
          || edit.text[start..].starts_with(')')
        {
          ""
        } else {
          " "
        };

        edit.set_selection(line.end, start);
        edit.insert(glue);
        edit.set_caret(line.end);
      }
    });

    Response::Edited
  }

  pub(crate) fn jump(&mut self, at: usize, edit: &mut TextEdit) {
    if let Mode::Visual { anchor, lines, .. } = self.mode {
      self.mode = Mode::Visual {
        anchor,
        cursor: at,
        lines,
      };
    } else {
      edit.set_caret(at);
    }

    self.show(edit);
  }

  pub(crate) fn key(
    &mut self,
    event: &KeyEvent,
    edit: &mut TextEdit,
  ) -> Response {
    let mods = event.mods;

    if self.mode == Mode::Insert {
      if event.key != Key::Escape {
        return Response::Ignored;
      }

      self.finish(edit);
      self.show(edit);

      return Response::Handled;
    }

    if mods.cmd {
      return Response::Ignored;
    }

    self.sync(edit);

    if !matches!(event.key, Key::Text(_))
      && self.keys.ends_with(['F', 'T', 'f', 'r', 't'])
    {
      self.keys.clear();
      return Response::Handled;
    }

    let text = match &event.key {
      Key::Escape => {
        if self.keys.is_empty() && self.mode == Mode::Normal {
          return Response::Ignored;
        }

        if self.keys.is_empty() {
          let at = self.cursor(edit);

          self.mode = Mode::Normal;

          edit.set_caret(at);
        }

        self.keys.clear();
        self.show(edit);

        return Response::Handled;
      }
      Key::Tab => return Response::Handled,
      Key::Text(text) if mods.ctrl => {
        self.keys.clear();

        let (action, count) = match text.as_str() {
          "b" => (Action::Move(Motion::Up), Some(Self::PAGE)),
          "d" => (Action::Move(Motion::Down), Some(Self::PAGE / 2)),
          "f" => (Action::Move(Motion::Down), Some(Self::PAGE)),
          "r" => (Action::Redo, None),
          "u" => (Action::Move(Motion::Up), Some(Self::PAGE / 2)),
          _ => return Response::Ignored,
        };

        return self.perform(action, count, edit);
      }
      Key::Text(text) => text.as_str(),
      _ if mods.alt || mods.shift => return Response::Ignored,
      Key::Backspace | Key::Left => "h",
      Key::Delete => "x",
      Key::Down | Key::Enter => "j",
      Key::End => "$",
      Key::Home => "0",
      Key::Right => "l",
      Key::Up => "k",
      _ => return Response::Ignored,
    };

    self.keys.push_str(text);

    let visual = matches!(self.mode, Mode::Visual { .. });

    match Parse::new(&self.keys, visual) {
      Parse::Action { action, count } => {
        self.keys.clear();
        self.perform(action, count, edit)
      }
      Parse::Pending => Response::Handled,
      Parse::Unknown => {
        self.keys.clear();
        Response::Handled
      }
    }
  }

  fn land(&mut self, edit: &mut TextEdit) -> Response {
    self.mode = Mode::Normal;

    let at = edit.anchor.min(edit.focus);

    edit.set_caret(at);

    Response::Edited
  }

  pub(crate) fn new(edit: &TextEdit) -> Self {
    let mut vim = Self {
      change: None,
      column: None,
      found: None,
      goal: None,
      keys: String::new(),
      mode: Mode::Normal,
      recording: None,
      redone: Vec::new(),
      register: Register::default(),
      span: (edit.anchor, edit.focus),
      undone: Vec::new(),
    };

    vim.reset(edit);

    vim
  }

  fn operate(
    &mut self,
    operator: Operator,
    target: Target,
    at: usize,
    count: Option<usize>,
    edit: &mut TextEdit,
  ) -> Response {
    let span = self.range(operator, target, at, count, edit);

    self.mode = Mode::Normal;

    let Some((range, lines)) = span else {
      edit.set_caret(at);
      return Response::Handled;
    };

    if matches!(
      operator,
      Operator::Change | Operator::Delete | Operator::Yank
    ) && (lines || !range.is_empty())
    {
      self.register = Register {
        lines,
        text: edit.text[range.clone()].to_owned(),
      };
    }

    match operator {
      Operator::Change => {
        let before = edit.history_len().0;

        let start = if lines {
          edit.text.indent(range.start).min(range.end)
        } else {
          range.start
        };

        edit.undo_group(|edit| {
          edit.set_selection(start, range.end);
          edit.insert("");
        });

        self.begin(before, edit);
      }
      Operator::Delete => {
        let (start, end) = if !lines {
          (range.start, range.end)
        } else if range.end < edit.text.len() {
          (range.start, range.end + 1)
        } else {
          (range.start.saturating_sub(1), range.end)
        };

        if start == end {
          return Response::Handled;
        }

        edit.undo_group(|edit| {
          edit.set_selection(start, end);
          edit.insert("");

          let at = range.start.min(edit.text.len());

          edit.set_caret(if lines { edit.text.indent(at) } else { at });
        });
      }
      Operator::Indent | Operator::Outdent => {
        let range = edit.text.line(range.start).start
          ..edit.text.line(edit.text.rest(range.end)).end.max(range.end);

        let text = edit.text[range.clone()]
          .split('\n')
          .map(|line| match operator {
            Operator::Outdent => line
              .strip_prefix("  ")
              .or_else(|| line.strip_prefix([' ', '\t']))
              .unwrap_or(line)
              .to_owned(),
            _ if line.is_empty() => String::new(),
            _ => format!("  {line}"),
          })
          .collect::<Vec<String>>()
          .join("\n");

        edit.undo_group(|edit| {
          edit.set_selection(range.start, range.end);
          edit.insert(&text);
          edit.set_caret(edit.text.indent(range.start));
        });
      }
      Operator::Lower | Operator::Toggle | Operator::Upper => {
        let text = &edit.text[range.clone()];

        let text = match operator {
          Operator::Lower => text.to_lowercase(),
          Operator::Upper => text.to_uppercase(),
          _ => text
            .chars()
            .flat_map(|c| {
              if c.is_uppercase() {
                c.to_lowercase().collect::<Vec<char>>()
              } else {
                c.to_uppercase().collect::<Vec<char>>()
              }
            })
            .collect::<String>(),
        };

        let forward = target == Target::Motion(Motion::Right);

        edit.undo_group(|edit| {
          edit.set_selection(range.start, range.end);
          edit.insert(&text);

          if !forward {
            edit.set_caret(range.start);
          }
        });
      }
      Operator::Yank => {
        let stay = lines
          && match target {
            Target::Lines => true,
            Target::Motion(motion) => motion != Motion::Up && at < range.end,
            Target::Extent { .. }
            | Target::Object { .. }
            | Target::Selection => false,
          };

        edit.set_caret(if stay { at } else { range.start });

        return Response::Handled;
      }
    }

    Response::Edited
  }

  fn paste(
    &mut self,
    before: bool,
    at: usize,
    count: Option<usize>,
    edit: &mut TextEdit,
  ) -> Response {
    let Register { lines, text } = self.register.clone();

    if text.is_empty() && !lines {
      return Response::Handled;
    }

    let times = count.unwrap_or(1);

    if let Some((range, whole)) =
      self.range(Operator::Delete, Target::Selection, at, None, edit)
    {
      self.mode = Mode::Normal;

      self.register = Register {
        lines: whole,
        text: edit.text[range.clone()].to_owned(),
      };

      let text = if lines && !whole {
        format!("\n{text}\n")
      } else {
        text
      };

      edit.undo_group(|edit| {
        edit.set_selection(range.start, range.end);
        edit.insert(&text);
        edit.set_caret(range.start);
      });

      return Response::Edited;
    }

    let line = edit.text.line(at);

    edit.undo_group(|edit| {
      if lines && before {
        edit.set_caret(line.start);
        edit.insert(&format!("{text}\n").repeat(times));
        edit.set_caret(edit.text.indent(line.start));
      } else if lines {
        edit.set_caret(line.end);
        edit.insert(&format!("\n{text}").repeat(times));
        edit.set_caret(edit.text.indent(line.end + 1));
      } else {
        edit.set_caret(if before {
          at
        } else {
          edit.text.after(at).min(line.end)
        });

        edit.insert(&text.repeat(times));
        edit.set_caret(edit.text.before(edit.focus));
      }
    });

    Response::Edited
  }

  fn perform(
    &mut self,
    action: Action,
    count: Option<usize>,
    edit: &mut TextEdit,
  ) -> Response {
    let change = match action {
      Action::Insert(_)
      | Action::Join
      | Action::Paste { .. }
      | Action::Replace(_) => Some(action),
      Action::Operate(operator, target) if operator != Operator::Yank => {
        let target = match (target, self.mode) {
          (
            Target::Selection,
            Mode::Visual {
              anchor,
              cursor,
              lines,
            },
          ) => {
            let text = &edit.text[anchor.min(cursor)..anchor.max(cursor)];

            Target::Extent {
              lines,
              size: if lines {
                text.matches('\n').count() + 1
              } else {
                text.chars().count() + 1
              },
            }
          }
          (target, _) => target,
        };

        Some(Action::Operate(operator, target))
      }
      _ => None,
    };

    if let Some(action) = change {
      self.change = Some(Change {
        action,
        count,
        text: None,
      });
    }

    let response = self.act(action, count, edit);

    if !matches!(action, Action::Move(Motion::Down | Motion::Up)) {
      self.goal = None;
    }

    if self.mode != Mode::Insert {
      self.show(edit);
    }

    response
  }

  fn range(
    &mut self,
    operator: Operator,
    target: Target,
    at: usize,
    count: Option<usize>,
    edit: &TextEdit,
  ) -> Option<(Range<usize>, bool)> {
    let text = edit.text.as_str();

    let whole = |a: usize, b: usize| {
      (text.line(a.min(b)).start..text.line(a.max(b)).end, true)
    };

    match target {
      Target::Extent { lines: true, size } => {
        let end = Motion::lines(text, at, size - 1, false).start;

        Some(whole(at, end))
      }
      Target::Extent { lines: false, size } => {
        let end = text[at..]
          .char_indices()
          .nth(size)
          .map_or(text.len(), |(offset, _)| at + offset);

        Some((at..end, false))
      }
      Target::Lines => {
        let end = Motion::lines(text, at, count.unwrap_or(1) - 1, false).start;

        Some(whole(at, end))
      }
      Target::Motion(motion) => {
        let motion = self.recall(motion)?;

        if operator == Operator::Change
          && let Motion::Word { big } = motion
          && at < text.len()
          && text.class(at, big) != Class::Blank
        {
          let end = Motion::run(text, at, big);

          let end = match count.unwrap_or(1) - 1 {
            0 => end,
            more => Motion::End { big }
              .apply(text, end, Some(more), 0)
              .unwrap_or(end),
          };

          return Some((at..text.after(end), false));
        }

        let to = motion.apply(text, at, count, 0)?;

        if motion.linewise() {
          return Some(whole(at, to));
        }

        let (start, end) = (at.min(to), at.max(to));

        if motion.inclusive() {
          return Some((start..text.after(end), false));
        }

        let crossed = &text[start..end];

        if matches!(motion, Motion::Word { .. }) {
          let kept = crossed.trim_end().len();

          let end = crossed[kept..]
            .find('\n')
            .map_or(end, |newline| start + kept + newline);

          return Some((start..end, false));
        }

        if end > start && crossed.ends_with('\n') {
          return Some(if start <= text.indent(start) {
            whole(start, end - 1)
          } else {
            (start..end - 1, false)
          });
        }

        Some((start..end, false))
      }
      Target::Object { around, object } => object
        .find(text, at, around)
        .map(|range| (range, object == Object::Paragraph)),
      Target::Selection => match self.mode {
        Mode::Insert | Mode::Normal => None,
        Mode::Visual {
          anchor,
          cursor,
          lines: true,
        } => Some(whole(anchor, cursor)),
        Mode::Visual { anchor, cursor, .. } => {
          Some((anchor.min(cursor)..text.after(anchor.max(cursor)), false))
        }
      },
    }
  }

  fn recall(&mut self, motion: Motion) -> Option<Motion> {
    match motion {
      Motion::Again { back: reverse } => match self.found? {
        Motion::Find { back, c, till, .. } => Some(Motion::Find {
          again: true,
          back: back != reverse,
          c,
          till,
        }),
        _ => None,
      },
      Motion::Find { .. } => {
        self.found = Some(motion);
        Some(motion)
      }
      _ => Some(motion),
    }
  }

  fn repeat(&mut self, count: Option<usize>, edit: &mut TextEdit) -> Response {
    let Some(change) = self.change.clone() else {
      return Response::Handled;
    };

    let inserts = matches!(
      change.action,
      Action::Insert(_) | Action::Operate(Operator::Change, _)
    );

    if inserts && change.text.is_none() {
      return Response::Handled;
    }

    let response = self.act(change.action, count.or(change.count), edit);

    if self.mode == Mode::Insert
      && let Some(text) = &change.text
    {
      edit.insert(text);

      self.finish(edit);

      return Response::Edited;
    }

    response
  }

  fn replace(
    &mut self,
    c: char,
    at: usize,
    count: Option<usize>,
    edit: &mut TextEdit,
  ) -> Response {
    let selected =
      self.range(Operator::Change, Target::Selection, at, None, edit);

    let visual = selected.is_some();

    let range = if let Some((range, _)) = selected {
      range
    } else {
      let line = edit.text.line(at);

      let times = count.unwrap_or(1);

      let ends = iter::successors(Some(at), |at| {
        (*at < line.end).then(|| edit.text.after(*at))
      })
      .take(times + 1)
      .collect::<Vec<usize>>();

      if ends.len() <= times {
        return Response::Handled;
      }

      at..ends[times]
    };

    self.mode = Mode::Normal;

    let text = edit.text[range.clone()]
      .split('\n')
      .map(|line| c.to_string().repeat(graphemes(line).count()))
      .collect::<Vec<String>>()
      .join("\n");

    edit.undo_group(|edit| {
      edit.set_selection(range.start, range.end);
      edit.insert(&text);
      edit.set_caret(if visual {
        range.start
      } else {
        range.start + text.len() - c.len_utf8()
      });
    });

    Response::Edited
  }

  pub(crate) fn reset(&mut self, edit: &TextEdit) {
    self.column = None;
    self.goal = None;
    self.keys.clear();
    self.mode = if edit.text.is_empty() {
      Mode::Insert
    } else {
      Mode::Normal
    };
    self.recording = None;
    self.redone.clear();
    self.span = (edit.anchor, edit.focus);
    self.undone.clear();
  }

  fn show(&mut self, edit: &mut TextEdit) {
    let text = &edit.text;

    match self.mode {
      Mode::Insert => {}
      Mode::Normal => {
        let at = text.rest(edit.focus);

        if (edit.anchor, edit.focus) != (at, at) {
          edit.set_caret(at);
        }
      }
      Mode::Visual {
        anchor,
        cursor,
        lines,
      } => {
        let (start, end) = (anchor.min(cursor), anchor.max(cursor));

        let (start, end) = if lines {
          let end = text.line(end).end;

          (text.line(start).start, text.after(end))
        } else {
          (start, text.after(end))
        };

        if cursor < anchor {
          edit.set_selection(end, start);
        } else {
          edit.set_selection(start, end);
        }
      }
    }

    self.span = (edit.anchor, edit.focus);
  }

  fn step(
    &mut self,
    motion: Motion,
    at: usize,
    count: Option<usize>,
    edit: &mut TextEdit,
  ) -> Response {
    let vertical = matches!(motion, Motion::Down | Motion::Up);

    if vertical
      && count.is_none()
      && !matches!(self.mode, Mode::Visual { lines: true, .. })
    {
      return Response::Travel {
        down: motion == Motion::Down,
      };
    }

    let column = if vertical {
      self.column.unwrap_or_else(|| {
        graphemes(&edit.text[edit.text.line(at).start..at]).count()
      })
    } else {
      0
    };

    self.column = match motion {
      Motion::Down | Motion::Up => Some(column),
      Motion::LineEnd => Some(usize::MAX),
      _ => None,
    };

    if let Some(to) = self
      .recall(motion)
      .and_then(|motion| motion.apply(&edit.text, at, count, column))
    {
      let to = edit.text.rest(to);

      if let Mode::Visual { anchor, lines, .. } = self.mode {
        self.mode = Mode::Visual {
          anchor,
          cursor: to,
          lines,
        };
      } else {
        edit.set_caret(to);
      }
    }

    Response::Handled
  }

  fn steps(groups: &mut Vec<(usize, usize)>, len: usize) -> usize {
    while let Some((before, after)) = groups.pop() {
      if after == len && before < after {
        return after - before;
      }

      if after < len {
        groups.push((before, after));
        break;
      }
    }

    1
  }

  fn sync(&mut self, edit: &mut TextEdit) {
    if self.span == (edit.anchor, edit.focus) {
      return;
    }

    self.column = None;
    self.goal = None;
    self.keys.clear();

    self.mode = match edit.anchor.cmp(&edit.focus) {
      Ordering::Equal => Mode::Normal,
      Ordering::Greater => Mode::Visual {
        anchor: edit.text.before(edit.anchor),
        cursor: edit.focus,
        lines: false,
      },
      Ordering::Less => Mode::Visual {
        anchor: edit.anchor,
        cursor: edit.text.before(edit.focus),
        lines: false,
      },
    };

    self.show(edit);
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn run(text: &str, keys: &str) -> (Vim, TextEdit) {
    let mut edit = TextEdit::new(text.replace('|', ""));

    edit.set_caret(text.find('|').unwrap());

    let mut vim = Vim::new(&edit);

    vim.mode = Mode::Normal;

    for c in keys.chars() {
      let event = KeyEvent {
        key: match c {
          '⎋' => Key::Escape,
          '®' => Key::Text("r".into()),
          c => Key::Text(c.into()),
        },
        mods: Mods {
          ctrl: c == '®',
          ..Mods::default()
        },
      };

      match vim.key(&event, &mut edit) {
        Response::Ignored => edit.insert(&c.to_string()),
        Response::Travel { down } => vim.arrive(None, down, &mut edit),
        _ => {}
      }
    }

    (vim, edit)
  }

  #[test]
  fn editing() {
    #[track_caller]
    fn case(text: &str, keys: &str, expected: &str) {
      let (_, edit) = run(text, keys);

      let mut actual = edit.text.clone();

      actual.insert(edit.focus, '|');

      assert_eq!(actual, expected, "{text:?} {keys:?}");
    }

    case("|foo bar", "x", "|oo bar");
    case("|foo bar", "3x", "| bar");
    case("fo|o", "x", "f|o");
    case("fo|o", "X", "f|o");
    case("|foo bar baz", "dw", "|bar baz");
    case("|foo bar baz", "2dw", "|baz");
    case("|foo bar baz", "d2w", "|baz");
    case("foo |bar\nbaz", "dw", "foo| \nbaz");
    case("foo b|ar baz", "daw", "foo |baz");
    case("foo b|ar baz", "diw", "foo | baz");
    case("foo |bar", "db", "|bar");
    case("|foo.bar baz", "dW", "|baz");
    case("|foo bar", "de", "| bar");
    case("fo|o\nbar\nbaz", "dd", "|bar\nbaz");
    case("foo\nba|r", "dd", "|foo");
    case("|foo\nbar\nbaz", "2dd", "|baz");
    case("|foo\nbar\nbaz", "dj", "|baz");
    case("foo\n|bar\nbaz", "dG", "|foo");
    case("|foo\nbar\n\nbaz", "d}", "|\nbaz");
    case("fo|o\nbar\n\nbaz", "d}", "f|o\n\nbaz");
    case("foo\nb|ar\n\nbaz", "dip", "|\nbaz");
    case("foo\nb|ar\n\nbaz", "dap", "|baz");
    case("fo|o bar", "D", "f|o");
    case("|foo, bar", "dt,", "|, bar");
    case("|foo, bar", "df,", "| bar");
    case("|a, b, c", "dt,", "|, b, c");
    case("|a, b, c", "t,;x", "a, |, c");
    case("|a, b, c", "d2f,", "| c");
    case("|a, b, c", "f,;x", "a, b| c");
    case("|a, b, c", "2f,,x", "a| b, c");
    case("a (b|c) d", "di(", "a (|) d");
    case("a (b|c) d", "dab", "a | d");
    case("a |(b (c)) d", "d%", "a | d");
    case("|a \"b c\" d", "ci\"e⎋", "a \"|e\" d");
    case("|foo bar", "cwbaz⎋", "ba|z bar");
    case("foo ba|r", "ccbaz⎋", "ba|z");
    case("  fo|o", "Sbar⎋", "  ba|r");
    case("|foo", "ibar⎋", "ba|rfoo");
    case("|foo", "abar⎋", "fba|roo");
    case("|foo bar", "Abaz⎋", "foo barba|z");
    case("  foo b|ar", "Ibaz⎋", "  ba|zfoo bar");
    case("  f|oo\nbar", "obaz⎋", "  foo\n  ba|z\nbar");
    case("foo\n|bar", "Obaz⎋", "foo\nba|z\nbar");
    case("|foo\n  bar\nbaz", "J", "foo| bar\nbaz");
    case("|foo\nbar\nbaz", "3J", "foo bar| baz");
    case("|foo", "rb", "|boo");
    case("|foo", "2rb", "b|bo");
    case("|foo", "4rb", "|foo");
    case("|foo", "~~", "FO|o");
    case("|foo bar", "gUw", "|FOO bar");
    case("|FOO bar", "guu", "|foo bar");
    case("|foo\nbar", ">>", "  |foo\nbar");
    case("  |foo\n  bar", "<j", "|foo\nbar");
    case("|foo\nbar", "yyp", "foo\n|foo\nbar");
    case("foo\n|bar", "yyP", "foo\n|bar\nbar");
    case("|foo\nbar", "ddp", "bar\n|foo");
    case("|foo bar", "ywP", "foo| foo bar");
    case("|ab", "xp", "b|a");
    case("|ab", "x3p", "baa|a");
    case("|foo bar baz", "vey", "|foo bar baz");
    case("|foo bar baz", "ved", "| bar baz");
    case("foo ba|r", "vbd", "foo| ");
    case("|foo\nbar\nbaz", "Vjd", "|baz");
    case("|foo bar", "viwU", "|FOO bar");
    case("|foo bar", "yiwwviwp", "foo |foo");
    case("|a b", "vowd", "|");
    case("|foo\nbar", "Vjrb", "|bbb\nbbb");
    case("|foo\nbar", "VjJ", "foo| bar");
    case("|foo foo foo", "cwbar⎋w.", "bar ba|r foo");
    case("|a\nb\nc", "dd.", "|c");
    case("|abcdef", "vld.", "|ef");
    case("|foo", "Abar⎋..", "foobarbarba|r");
    case("|foo bar", "cwbaz⎋u", "|foo bar");
    case("|foo bar", "cwbaz⎋u®", "baz| bar");
    case("|foo bar", "dwu", "|foo bar");
    case("|é👨‍👩‍👧b", "lx", "é|b");
    case("|foo", "dqx", "|oo");
    case("|foo", "d⎋x", "|oo");
  }

  #[test]
  fn moving() {
    #[track_caller]
    fn case(text: &str, keys: &str, expected: usize) {
      let (vim, edit) = run(text, keys);

      assert_eq!(vim.cursor(&edit), expected, "{text:?} {keys:?}");
    }

    let text = "|foo bar.baz\n\n  bob\nqux";

    case(text, "l", 1);
    case(text, "9l", 9);
    case(text, "99l", 10);
    case(text, "lh", 0);
    case(text, "$", 10);
    case(text, "$0", 0);
    case(text, "w", 4);
    case(text, "2w", 7);
    case(text, "2W", 12);
    case(text, "4w", 12);
    case(text, "5w", 15);
    case(text, "e", 2);
    case(text, "2e", 6);
    case(text, "2E", 10);
    case(text, "$b", 8);
    case(text, "$B", 4);
    case(text, "$ge", 7);
    case(text, "$gE", 2);
    case(text, "G", 19);
    case(text, "Gb", 15);
    case(text, "G2b", 12);
    case(text, "3G", 15);
    case(text, "3Gk", 12);
    case(text, "99G", 19);
    case(text, "Ggg", 0);
    case(text, "3G0", 13);
    case(text, "3G0^", 15);
    case(text, "}", 12);
    case(text, "2}", 21);
    case(text, "G{", 12);
    case(text, "2j", 13);
    case(text, "$3j", 21);
    case(text, "Fx", 0);
    case(text, "tb", 3);
    case(text, "$Tb", 9);
  }
}
