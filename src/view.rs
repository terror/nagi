use super::*;

const BAR: f32 = 44.0;

const CARD: f32 = 520.0;

const GUTTER: f32 = 32.0;

const MEASURE: f32 = 620.0;

const ROW: f32 = 36.0;

fn bar(s: &State, palette: &Palette) -> El {
  row()
    .key("bar")
    .pin(Some(0.0), Some(0.0), Some(0.0), None)
    .h(BAR)
    .items_center()
    .justify_center()
    .fill(palette.ground)
    .window_drag()
    .children(s.document.name.as_ref().map(|name| {
      text(name.title().to_owned())
        .key("title")
        .font(typography::CAPTION)
        .color(palette.muted)
    }))
}

fn entry(entry: &Entry, index: usize, selected: bool, palette: &Palette) -> El {
  let (title, detail, color) = match entry {
    Entry::Create(name) => (format!("Create “{name}”"), None, palette.accent),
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

fn failure(error: &str, palette: &Palette) -> El {
  row()
    .key("error")
    .pin(Some(0.0), None, Some(0.0), Some(0.0))
    .px(GUTTER)
    .py(14.0)
    .justify_center()
    .child(
      text(error.to_owned())
        .font(typography::CAPTION)
        .color(palette.danger),
    )
}

fn page(s: &State, palette: &Palette, height: f32) -> El {
  let Decorations {
    fills,
    spans,
    strikes,
  } = s.document.decorations(palette);

  let top = BAR + 24.0;

  col()
    .key("page")
    .w_full()
    .grow(1.0)
    .min_h(0.0)
    .items_center()
    .px(GUTTER)
    .pt(top)
    .pb(height * 0.4)
    .scroll(ScrollSpec::default())
    .child(
      text_input(&s.document.edit, typography::BODY)
        .key(State::EDITOR)
        .w_full()
        .max_w(MEASURE)
        .min_h((height * 0.6 - top).max(0.0))
        .wrap()
        .color(palette.ink)
        .caret(palette.accent, palette.selection)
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
        .on_edit(|s: &mut State| &mut s.document.edit)
        .on_input_change(State::edited),
    )
}

fn switcher(switcher: &Switcher, palette: &Palette, height: f32) -> El {
  let field = text_input(&switcher.edit, typography::FIELD)
    .key("switcher-field")
    .w_full()
    .single_line()
    .autofocus()
    .color(palette.ink)
    .caret(palette.accent, palette.selection)
    .placeholder("Open or create a note", palette.marker)
    .on_edit(|s: &mut State| &mut s.switcher.edit)
    .on_input_change(State::searched);

  let entries = switcher.entries.iter().enumerate().map(|(index, item)| {
    entry(item, index, index == switcher.selected, palette)
  });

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
        .children(entries),
    )
}

pub(crate) fn view(s: &State, cx: &mut Cx<State>) -> El {
  let palette = Palette::new(cx.system_dark());

  let (_, height) = cx.window_size();

  cx.foreground(palette.ink);

  col()
    .key("window")
    .w_full()
    .h_full()
    .fill(palette.ground)
    .child(page(s, &palette, height))
    .child(bar(s, &palette))
    .children(s.error.as_deref().map(|error| failure(error, &palette)))
    .children(
      s.switcher
        .open
        .then(|| switcher(&s.switcher, &palette, height)),
    )
}
