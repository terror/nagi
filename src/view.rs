use super::*;

const BAR: f32 = 44.0;

const CARD: f32 = 520.0;

const FIND: f32 = 280.0;

const GUTTER: f32 = 32.0;

const MEASURE: f32 = 620.0;

const ROW: f32 = 36.0;

const ROWS: u8 = 8;

const SAMPLE: &str =
  "Nagi is the lull between winds, when the sea goes flat and holds the sky.";

fn bar(s: &State, palette: &Palette) -> El {
  let title = if s.setting.is_some() {
    Some("Settings".to_owned())
  } else {
    s.document
      .name
      .as_ref()
      .filter(|_| !s.settings.focus)
      .map(|name| name.title().to_owned())
  };

  row()
    .key("bar")
    .pin(Some(0.0), Some(0.0), Some(0.0), None)
    .h(BAR)
    .items_center()
    .justify_center()
    .gap(10.0)
    .fill(palette.ground)
    .window_drag()
    .children(title.map(|title| {
      text(title)
        .key("title")
        .font(typography::CAPTION)
        .color(palette.muted)
    }))
    .children(s.tally().filter(|_| s.setting.is_none()).map(|tally| {
      text(tally)
        .key("count")
        .font(typography::CAPTION)
        .color(palette.marker)
    }))
}

fn entry(
  entry: &Entry,
  index: usize,
  selected: bool,
  armed: bool,
  palette: &Palette,
) -> El {
  let (title, detail, color) = match entry {
    Entry::Note(name) if armed => (
      format!("Delete “{}”?", name.title()),
      Some("⌘⌫ again to delete".to_owned()),
      palette.danger,
    ),
    Entry::Command(command) => (
      command.title().to_owned(),
      Some(command.keys().to_owned()),
      palette.ink,
    ),
    Entry::Create(name) => (format!("Create “{name}”"), None, palette.accent),
    Entry::Hit(hit) => (
      hit.line.clone(),
      Some(hit.name.title().to_owned()),
      palette.muted,
    ),
    Entry::Note(name) => (
      name.title().to_owned(),
      name.folder().map(str::to_owned),
      palette.ink,
    ),
  };

  let entry = row()
    .key(format!("switcher-entry-{index}"))
    .w_full()
    .h(ROW)
    .px(10.0)
    .gap(12.0)
    .center_y()
    .radius(8.0)
    .child(
      text(title)
        .font(typography::ROW)
        .color(color)
        .truncate()
        .shrink(),
    )
    .child(el().grow(1.0))
    .children(
      detail
        .map(|detail| text(detail).font(typography::ROW).color(palette.muted)),
    )
    .on_press(move |s: &mut State, tx: &mut Tx| s.pick(index, tx));

  if selected {
    entry.fill(palette.selection)
  } else {
    entry.hover_fill(palette.hover)
  }
}

fn failure(key: &'static str, message: &str, color: Color) -> El {
  row()
    .key(key)
    .pin(Some(0.0), None, Some(0.0), Some(0.0))
    .px(GUTTER)
    .py(14.0)
    .justify_center()
    .child(
      text(message.to_owned())
        .font(typography::CAPTION)
        .color(color),
    )
}

fn find(find: &Find, palette: &Palette) -> El {
  let field = text_input(&find.edit, typography::ROW)
    .key(Find::FIELD)
    .label("Find in note")
    .grow(1.0)
    .single_line()
    .autofocus()
    .color(palette.ink)
    .caret(palette.accent, palette.selection)
    .placeholder("Find", palette.marker)
    .on_edit(|s: &mut State| &mut s.find.edit)
    .on_input_change(State::sought);

  row()
    .key("find")
    .pin(None, Some(4.0), Some(12.0), None)
    .w(FIND)
    .px(12.0)
    .py(8.0)
    .gap(10.0)
    .center_y()
    .radius(10.0)
    .fill(palette.surface)
    .border(1.0, palette.faint)
    .child(field)
    .child(
      text(find.status())
        .key("find-status")
        .font(typography::CAPTION)
        .color(palette.muted),
    )
}

fn page(s: &State, palette: &Palette, height: f32) -> El {
  let Decorations {
    fills,
    spans,
    strikes,
  } =
    s.document
      .decorations(palette, s.settings.focus, s.settings.size.points());

  let top = BAR + 24.0;

  let block = s.settings.vim && !s.vim.inserting();

  let highlights = s
    .find
    .highlights(s.document.window(), palette)
    .into_iter()
    .chain(block.then(|| s.vim.highlight(&s.document.edit, palette)))
    .collect::<Vec<TextHighlight>>();

  let editor = text_input(&s.document.edit, s.settings.body())
    .key(State::EDITOR)
    .label("Note")
    .w_full()
    .max_w(s.settings.width.measure())
    .min_h((height * 0.6 - top).max(0.0))
    .wrap()
    .color(if s.settings.focus {
      palette.dim
    } else {
      palette.ink
    })
    .caret(
      if block {
        Color::TRANSPARENT
      } else {
        palette.accent
      },
      palette.selection,
    )
    .caret_style(CaretStyle {
      width: 2.0,
      ..CaretStyle::DEFAULT
    })
    .placeholder("Write", palette.marker)
    .return_inserts_newline(true)
    .reveal_caret_on_focus(true)
    .line_home_end(true)
    .spans(spans)
    .line_fills(fills)
    .text_decorations(strikes)
    .text_highlights(highlights)
    .on_edit(|s: &mut State| &mut s.document.edit)
    .on_input_change(State::edited);

  let style = palette.diagram(s.settings.width.measure());

  let editor = s.document.diagrams().iter().enumerate().fold(
    editor,
    |editor, (index, Diagram { range, source })| {
      editor.line_widget_auto(
        range.end,
        memo(format!("drawing-{index}"), (source, &style), || {
          col().children(rune_mermaid::render(source, &style).map(|diagram| {
            col()
              .key(format!("diagram-{index}"))
              .items_center()
              .py(12.0)
              .child(diagram)
          }))
        }),
      )
    },
  );

  let editor = if s.document.windowed() || s.document.coded() {
    editor.on_layout_tx(move |_: &mut State, [x, _, width, _], tx| {
      tx.live_only();

      tx.text_offset_at(
        State::EDITOR,
        x + width / 2.0,
        height / 2.0,
        |s: &mut State, at, tx| {
          if !at.is_some_and(|at| s.document.attend(at)) {
            tx.live_only();
          }
        },
      );
    })
  } else {
    editor
  };

  col()
    .key(format!("page-{}", s.serial))
    .w_full()
    .grow(1.0)
    .min_h(0.0)
    .items_center()
    .px(GUTTER)
    .pt(top)
    .pb(height * 0.4)
    .scroll(ScrollSpec::default())
    .scroll_margin(height * 0.25)
    .child(editor)
}

fn settings(s: &State, selected: Setting, palette: &Palette) -> El {
  let rows = Setting::ALL.into_iter().map(|setting| {
    let chosen = s.settings.chosen(setting);

    let options =
      setting
        .options()
        .into_iter()
        .enumerate()
        .map(|(index, option)| {
          let pill = row()
            .key(format!("setting-{}-{index}", setting.key()))
            .px(9.0)
            .py(4.0)
            .radius(7.0)
            .on_press(move |s: &mut State, _: &mut Tx| {
              s.adjust(setting, index);
            });

          if index == chosen {
            pill
              .fill(palette.surface)
              .border(1.0, palette.faint)
              .child(text(option).font(typography::ROW).color(palette.ink))
          } else {
            pill
              .border(1.0, Color::TRANSPARENT)
              .hover_fill(palette.hover)
              .child(text(option).font(typography::ROW).color(palette.muted))
          }
        });

    let folder = (setting == Setting::Folder).then(|| {
      [
        text(s.library.root().to_string())
          .key("setting-folder-path")
          .font(typography::ROW)
          .color(palette.muted)
          .truncate()
          .shrink(),
        row()
          .key("setting-folder-choose")
          .px(9.0)
          .py(4.0)
          .radius(7.0)
          .fill(palette.surface)
          .border(1.0, palette.faint)
          .on_press(State::browse)
          .child(text("Choose…").font(typography::ROW).color(palette.ink)),
      ]
    });

    let line = row()
      .key(format!("setting-{}", setting.key()))
      .w_full()
      .h(ROW + 8.0)
      .px(10.0)
      .gap(4.0)
      .center_y()
      .radius(8.0)
      .child(
        text(setting.title())
          .font(typography::ROW)
          .color(palette.ink)
          .mr(12.0),
      )
      .child(el().grow(1.0))
      .children(options)
      .children(folder.into_iter().flatten());

    if setting == selected {
      line.fill(palette.selection)
    } else {
      line
    }
  });

  col()
    .key("settings")
    .w_full()
    .grow(1.0)
    .min_h(0.0)
    .items_center()
    .px(GUTTER)
    .pt(BAR + 24.0)
    .pb(48.0)
    .scroll(ScrollSpec::default())
    .child(
      col()
        .w_full()
        .max_w(MEASURE)
        .gap(2.0)
        .children(rows)
        .child(el().w_full().h(1.0).my(20.0).fill(palette.faint))
        .child(
          text(SAMPLE)
            .key("settings-sample")
            .font(s.settings.body())
            .color(palette.ink)
            .wrap()
            .w_full()
            .max_w(s.settings.width.measure())
            .px(10.0),
        )
        .child(
          text("↑ ↓ to move, ← → to change, esc to return")
            .font(typography::CAPTION)
            .color(palette.marker)
            .px(10.0)
            .mt(24.0),
        ),
    )
}

fn switcher(switcher: &Switcher, palette: &Palette, height: f32) -> El {
  let prompt = if switcher.renaming {
    "Rename this note"
  } else {
    "Search notes and commands"
  };

  let field = text_input(&switcher.edit, typography::FIELD)
    .key("switcher-field")
    .label(prompt)
    .w_full()
    .single_line()
    .autofocus()
    .color(palette.ink)
    .caret(palette.accent, palette.selection)
    .placeholder(prompt, palette.marker)
    .on_edit(|s: &mut State| &mut s.switcher.edit)
    .on_input_change(State::searched);

  let entries = switcher.entries.iter().enumerate().map(|(index, item)| {
    let selected = index == switcher.selected;

    entry(item, index, selected, selected && switcher.armed, palette)
  });

  let rows = f32::from(
    u8::try_from(switcher.entries.len())
      .unwrap_or(ROWS)
      .min(ROWS),
  );

  let list = if switcher.entries.len() > usize::from(ROWS) {
    rows * (ROW + 2.0) + ROW * 0.5
  } else {
    rows * (ROW + 2.0) - 2.0
  };

  col()
    .key("switcher")
    .modal_trap()
    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
    .items_center()
    .px(GUTTER)
    .pt(height * 0.16)
    .child(
      el()
        .key("switcher-scrim")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(palette.scrim)
        .on_press(State::dismiss),
    )
    .child(
      col()
        .key("switcher-card")
        .w_full()
        .max_w(CARD)
        .padding(8.0)
        .gap(2.0)
        .radius(14.0)
        .fill(palette.surface)
        .border(1.0, palette.faint)
        .shadow(16.0, 48.0, palette.shadow)
        .child(el().w_full().padding(10.0).child(field))
        .children((rows > 0.0).then(|| {
          col()
            .key(State::MENU)
            .w_full()
            .h(list)
            .gap(2.0)
            .scroll(ScrollSpec::default())
            .scroll_edge_fade(ROW * 0.5)
            .children(entries)
        })),
    )
}

fn upgrade(version: &str, restarting: bool, palette: &Palette) -> El {
  let line = row()
    .key("update")
    .pin(Some(0.0), None, Some(0.0), Some(0.0))
    .px(GUTTER)
    .py(10.0)
    .gap(12.0)
    .justify_center()
    .center_y();

  if restarting {
    return line.child(
      text("Restarting…")
        .font(typography::CAPTION)
        .color(palette.muted),
    );
  }

  line
    .child(
      text(format!("Version {version} is ready"))
        .font(typography::CAPTION)
        .color(palette.muted),
    )
    .child(
      row()
        .key("update-restart")
        .px(10.0)
        .py(4.0)
        .radius(7.0)
        .fill(palette.surface)
        .border(1.0, palette.faint)
        .on_press(State::restart)
        .child(
          text("Restart to update")
            .font(typography::CAPTION)
            .color(palette.accent),
        ),
    )
}

pub(crate) fn view(s: &State, cx: &mut Cx<State>) -> El {
  let palette = Palette::new(s.settings.appearance.dark(cx.system_dark()));

  let (_, height) = cx.window_size();

  cx.foreground(palette.ink);

  col()
    .key("window")
    .w_full()
    .h_full()
    .fill(palette.ground)
    .child(match s.setting {
      None => page(s, &palette, height),
      Some(setting) => settings(s, setting, &palette),
    })
    .child(bar(s, &palette))
    .children(s.find.open.then(|| find(&s.find, &palette)))
    .children(match (&s.error, &s.notice, &s.upgrade) {
      (Some(error), _, _) => Some(failure("error", error, palette.danger)),
      (None, Some(notice), _) => Some(failure("notice", notice, palette.muted)),
      (None, None, Some(version)) => {
        Some(upgrade(version, s.restarting, &palette))
      }
      (None, None, None) => None,
    })
    .children(
      s.switcher
        .open
        .then(|| switcher(&s.switcher, &palette, height)),
    )
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn diagrams() {
    TestApp::new(&[(
      "foo",
      "```mermaid\ngraph LR\nfoo --> bar\n```\n\n```mermaid\nbaz\n```",
    )])
    .shown("diagram-0")
    .absent("diagram-1")
    .key(Key::Backspace)
    .document(
      Some("foo"),
      "```mermaid\ngraph LR\nfoo --> bar\n```\n\n```mermaid\nbaz\n``",
    )
    .shown("diagram-0")
    .settle();

    TestApp::new(&[("foo", "```mermaid\ngra\n```")])
      .key(Key::Up)
      .text("ph LR;bar")
      .document(Some("foo"), "```mermaid\ngraph LR;bar\n```")
      .absent("diagram-0")
      .settle()
      .shown("diagram-0");
  }

  #[test]
  fn layout() {
    TestApp::new(&[])
      .rect("bar", [0.0, 0.0, 880.0, 44.0])
      .rect(State::EDITOR, [130.0, 68.0, 620.0, 364.0])
      .command('p')
      .rect("switcher-card", [180.0, 115.203_125, 520.0, 288.0]);

    TestApp::new(&[
      ("a", ""),
      ("b", ""),
      ("c", ""),
      ("d", ""),
      ("e", ""),
      ("f", ""),
      ("g", ""),
      ("h", ""),
      ("i", ""),
    ])
    .command('p')
    .rect("switcher-card", [180.0, 115.203_125, 520.0, 384.0])
    .key(Key::Up)
    .rect("switcher-entry-13", [188.0, 455.203_13, 504.0, 36.0])
    .key(Key::Down)
    .rect("switcher-entry-0", [188.0, 169.203_13, 504.0, 36.0]);
  }

  #[test]
  fn scrolling() {
    let mut app = TestApp::new(&[("foo", &"bar\n".repeat(60)), ("baz", "")]);

    app
      .scroll(1297.0)
      .caret([130.0, 511.0, 2.0, 29.0])
      .key(Key::Up)
      .wheel(-100.0)
      .scroll(1397.0)
      .caret([130.0, 382.0, 2.0, 29.0])
      .command('p')
      .key(Key::Enter)
      .settle()
      .scroll(0.0)
      .caret([130.0, 68.0, 2.0, 29.0]);

    for _ in 0..40 {
      app.key(Key::Enter);
    }

    app
      .scroll(717.0)
      .caret([130.0, 511.0, 2.0, 29.0])
      .command('p')
      .key(Key::Enter)
      .settle()
      .selection(236..236)
      .scroll(1397.0)
      .caret([130.0, 382.0, 2.0, 29.0]);
  }

  #[test]
  fn indenting() {
    let mut app =
      TestApp::new(&[("foo", &format!("```\n{}  bar", "  bar\n".repeat(60)))]);

    app.scroll(1326.0);

    for _ in 0..10 {
      app.key(Key::Enter);
    }

    app.scroll(1616.0);
  }

  #[test]
  fn seeking() {
    TestApp::new(&[("foo", &format!("foo\n{}", "bar\n".repeat(60)))])
      .scroll(1326.0)
      .command('f')
      .rect("find", [588.0, 4.0, 280.0, 36.0])
      .text("foo")
      .scroll(0.0)
      .key(Key::Escape)
      .selection(0..3);
  }

  #[test]
  fn tinting() {
    TestApp::new(&[(
      "foo",
      &format!(
        "```rust\nlet\n```\n{}```rust\nfn\n```",
        "bar\n".repeat(5000),
      ),
    )])
    .tints(&[(20024..20026, Tint::Keyword)])
    .wheel(2_000_000.0)
    .tints(&[(8..11, Tint::Keyword)]);
  }

  #[test]
  fn windowing() {
    TestApp::new(&[("foo", &"# bar\n".repeat(40_000))])
      .window(141_696..240_000)
      .wheel(2_000_000.0)
      .scroll(0.0)
      .window(0..98_304)
      .text("a")
      .window(141_697..240_001);
  }
}
