use super::*;

pub(crate) struct Document {
  pub(crate) attention: usize,
  carry: Option<(usize, String)>,
  pub(crate) dirty: bool,
  pub(crate) due: f64,
  pub(crate) edit: TextEdit,
  pub(crate) markup: Markup,
  pub(crate) modified: Option<SystemTime>,
  pub(crate) name: Option<Name>,
  pub(crate) provisional: bool,
  syntax: Syntax,
}

impl Document {
  const RADIUS: usize = 48 << 10;

  pub(crate) fn assist(&mut self, event: &KeyEvent) -> bool {
    let mods = event.mods;

    self.carry = None;

    if mods.alt || mods.ctrl && !mods.cmd {
      return false;
    }

    match &event.key {
      Key::Backspace if !mods.cmd && !mods.shift => self.unfence(),
      Key::Enter if mods.cmd => self.escape(),
      Key::Enter if !mods.shift => self.newline(),
      Key::Tab if !mods.cmd => self.indent(mods.shift),
      Key::Text(text) if text == "`" && !mods.cmd => self.backtick(),
      _ => false,
    }
  }

  pub(crate) fn attend(&mut self, at: usize) -> bool {
    let moved = self.shift(at)
      || self.syntax.coded && at.abs_diff(self.syntax.center) > Syntax::SLACK;

    if moved {
      self.lex(at);
    }

    moved
  }

  fn backtick(&mut self) -> bool {
    let (start, end) = self.edit.range();

    let text = &self.edit.text;

    if start < end {
      if text[start..end].contains('\n') || self.markup.block(start).is_some() {
        return false;
      }

      let wrapped = format!("`{}`", &text[start..end]);

      let (anchor, focus) = (self.edit.anchor, self.edit.focus);

      self.edit.undo_group(|edit| {
        edit.insert(&wrapped);
        edit.set_selection(anchor + 1, focus + 1);
      });

      return true;
    }

    let line = self.line(start);

    let indent = text[line.start..start].strip_suffix("``");

    let Some(indent) = indent.filter(|indent| {
      line.end == start
        && indent.len() < 4
        && indent.bytes().all(|byte| byte == b' ')
    }) else {
      return false;
    };

    if self.markup.block(start).is_some() {
      return false;
    }

    let completion = format!("`\n{indent}```");

    self.edit.undo_group(|edit| {
      edit.insert(&completion);
      edit.set_caret(start + 1);
    });

    true
  }

  fn body(&self, at: usize) -> Option<Range<usize>> {
    let block = self.markup.block(at)?;

    let line = self.line(at);

    (line.start > block.start && !(block.closed && line.end == block.end))
      .then_some(line)
  }

  pub(crate) fn coded(&self) -> bool {
    self.syntax.coded
  }

  pub(crate) fn decorations(
    &self,
    palette: &Palette,
    spotlight: bool,
    size: f32,
  ) -> Decorations {
    if self.markup.matches(&self.edit.text) {
      Decorations::new(
        &self.markup,
        self.window(),
        palette,
        spotlight.then(|| self.paragraph()),
        size,
        &self.syntax.tints,
        &self.syntax.blocks,
      )
    } else {
      Decorations::default()
    }
  }

  fn delete(&mut self, range: Range<usize>) -> bool {
    self.edit.undo_group(|edit| {
      edit.set_selection(range.start, range.end);
      edit.insert("");
    });

    true
  }

  pub(crate) fn diagrams(&self) -> &[Diagram] {
    if self.markup.matches(&self.edit.text) {
      &self.syntax.diagrams
    } else {
      &[]
    }
  }

  pub(crate) fn draw(&mut self) {
    if self.markup.matches(&self.edit.text) {
      self.syntax.draw(&self.edit.text);
    }
  }

  pub(crate) fn edited(&mut self, due: f64) {
    if let Some((at, indent)) = self.carry.take()
      && self.edit.range() == (at, at)
      && self.edit.text[..at].ends_with('\n')
    {
      self.edit.insert(&indent);
    }

    self.markup.update(&self.edit.text);
    self.shift(self.edit.focus);
    self.lex(self.edit.focus);
    self.dirty = true;
    self.due = due;
  }

  fn escape(&mut self) -> bool {
    let Some(block) = self
      .markup
      .block(self.edit.focus)
      .filter(|block| block.closed)
    else {
      return false;
    };

    self.edit.undo_group(|edit| {
      edit.set_caret(block.end);
      edit.insert("\n");
    });

    true
  }

  fn indent(&mut self, back: bool) -> bool {
    let (start, end) = self.edit.range();

    let Some(line) = self.body(start).filter(|_| start == end) else {
      return false;
    };

    if !back {
      self.edit.insert("  ");
      return true;
    }

    let spaces = self.edit.text.as_bytes()[line.start..line.end]
      .iter()
      .take(2)
      .take_while(|byte| **byte == b' ')
      .count();

    if spaces == 0 {
      return false;
    }

    self.edit.undo_group(|edit| {
      edit.set_selection(line.start, line.start + spaces);
      edit.insert("");
      edit.set_caret(start.saturating_sub(spaces).max(line.start));
    });

    true
  }

  fn lex(&mut self, center: usize) {
    self
      .syntax
      .update(&self.markup, &self.edit.text, self.window(), center);
  }

  fn line(&self, at: usize) -> Range<usize> {
    self.edit.text.line(at)
  }

  pub(crate) fn new(name: Option<Name>, text: String) -> Self {
    let markup = Markup::new(&text);

    let end = text.len();

    let mut edit = TextEdit::new(text).with_return_inserts_newline(true);

    edit.set_caret(end);

    edit.focused = true;

    let provisional = name.is_none();

    let mut document = Self {
      attention: end,
      carry: None,
      dirty: false,
      due: 0.0,
      edit,
      markup,
      modified: None,
      name,
      provisional,
      syntax: Syntax::new(),
    };

    document.lex(end);

    document
  }

  fn newline(&mut self) -> bool {
    let (start, end) = self.edit.range();

    let line = self.line(start);

    let before = &self.edit.text[line.start..start];

    let indent =
      &before[..before.len() - before.trim_start_matches([' ', '\t']).len()];

    if start == end && !indent.is_empty() && self.body(start).is_some() {
      self.carry = Some((start + 1, indent.into()));
    }

    false
  }

  pub(crate) fn paragraph(&self) -> Range<usize> {
    let window = self.window();

    let text = self.edit.text.as_bytes();

    let at = self.edit.focus.clamp(window.start, window.end);

    let before = &text[window.start..at];

    let after = &text[at..window.end];

    if before.last().is_none_or(|byte| *byte == b'\n')
      && after.first().is_none_or(|byte| *byte == b'\n')
    {
      return at..at;
    }

    let start = before
      .windows(2)
      .rposition(|pair| pair == b"\n\n")
      .map_or(window.start, |index| window.start + index + 2);

    let end = after
      .windows(2)
      .position(|pair| pair == b"\n\n")
      .map_or(window.end, |index| at + index);

    start..end
  }

  pub(crate) fn replace(&mut self, text: String) {
    self.edit.replace_text(text);
    self.markup.update(&self.edit.text);
    self.lex(self.edit.focus);
    self.draw();
  }

  fn shift(&mut self, at: usize) -> bool {
    let moved = at.abs_diff(self.attention) > Self::RADIUS / 2;

    if moved {
      self.attention = at;
    }

    moved
  }

  #[cfg(test)]
  pub(crate) fn tints(&self) -> &[(Range<usize>, Tint)] {
    &self.syntax.tints
  }

  fn unfence(&mut self) -> bool {
    let (start, end) = self.edit.range();

    let text = &self.edit.text;

    if start != end || !text[start..].starts_with('\n') {
      return false;
    }

    let empty = start > 0 && text.as_bytes()[start - 1] == b'\n';

    if !empty && !text[..start].ends_with("```") {
      return false;
    }

    let Some(block) = self.markup.block(start).filter(|block| block.closed)
    else {
      return false;
    };

    let (open, close) = (self.line(block.start), self.line(block.end));

    if empty && open.end + 1 == start && close.start == start + 1 {
      return self.delete(block.start..block.end);
    }

    if open.end == start
      && close.start == start + 1
      && text[open].trim_start_matches(' ') == "```"
    {
      return self.delete(start - 1..block.end);
    }

    false
  }

  pub(crate) fn window(&self) -> Range<usize> {
    let len = self.edit.text.len();

    if !self.windowed() {
      return 0..len;
    }

    let start = self
      .attention
      .saturating_sub(Self::RADIUS)
      .min(len - 2 * Self::RADIUS);

    start..start + 2 * Self::RADIUS
  }

  pub(crate) fn windowed(&self) -> bool {
    self.edit.text.len() > 2 * Self::RADIUS
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn decorations() {
    let palette = Palette::new(false);

    assert_eq!(
      Document::new(None, "```\n\nfoo\n```\n\n```\n```".into())
        .decorations(&palette, false, 17.0)
        .fills,
      [
        LineFill::new(0, 12).bg(palette.code).radius(6.0),
        LineFill::new(14, 21).bg(palette.code).radius(6.0),
      ],
    );
  }

  #[test]
  fn paragraph() {
    #[track_caller]
    fn case(text: &str, at: usize, expected: Range<usize>) {
      let mut document = Document::new(None, text.into());

      document.edit.set_caret(at);

      assert_eq!(document.paragraph(), expected);
    }

    case("", 0, 0..0);
    case("foo", 1, 0..3);
    case("foo\nbar\n\nbaz", 0, 0..7);
    case("foo\nbar\n\nbaz", 7, 0..7);
    case("foo\nbar\n\nbaz", 8, 8..8);
    case("foo\nbar\n\nbaz", 9, 9..12);
    case("foo\n", 4, 4..4);
  }
}
