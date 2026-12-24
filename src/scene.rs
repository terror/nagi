use super::*;

const BUOY: &str = "\
# Buoy

The reading comes from the buoy off the point, once a minute. It is calm when \
the wind drops below a knot.

```rust
// The lull between winds.
fn nagi(sea: &Sea) -> bool {
    let wind = sea.wind();

    wind.knots() < 1.0 && sea.holds(\"sky\")
}
```

Ask it from the shell before the tide turns:

```sh
curl -s \"https://example.com/buoy.json\" | jq '.wind'
```

Anything without a language stays plain.
";

const FERRY: &str = "\
# Ferry

Whether to go across, decided at the slip.

```mermaid
graph LR
    A[Check the wind] --> B{Below a knot?}
    B -->|Yes| C[Take the ferry]
    B -->|No| D[Stay and write]
```

The note stays plain text. The picture sits under it.
";

pub(crate) const NOTES: &[(&str, &str)] = &[
  ("Still water.md", STILL_WATER),
  (
    "Harbour walk.md",
    "# Harbour walk\n\nLow tide at six. Bring the grey notebook.\n",
  ),
  (
    "Letters/To Mara.md",
    "# To Mara\n\nThe ferry was late again, which suited me.\n",
  ),
  (
    "Reading.md",
    "# Reading\n\n- [x] The Sea Around Us\n- [ ] A Field Guide to Getting Lost\n",
  ),
];

pub(crate) const SCENES: &[Scene] = &[
  ("code", code),
  ("diagram", diagram),
  ("empty", empty),
  ("settings", settings),
  ("switcher", State::show),
  ("update", update),
  ("writing", writing),
];

const STILL_WATER: &str = "\
# Still water

Nagi is the lull between winds, when the sea goes flat and holds the sky.

A note is a file. A folder is the library. There is nothing else to keep \
track of, so **nothing asks for attention** but the sentence you are in.

## What stays

- Plain Markdown, styled in place as you type
- Every keystroke saved without being asked
- One switcher for every note, a *single* shortcut away

> Write first. Arrange later.

Links stay readable, like [the tide tables](https://example.com/tides), \
and so does `inline code`.
";

type Scene = (&'static str, fn(&mut State));

fn code(s: &mut State) {
  s.document = Document::new(None, BUOY.into());
  s.document.edit.set_caret(0);
}

fn diagram(s: &mut State) {
  s.document = Document::new(None, FERRY.into());
  s.document.edit.set_caret(0);
}

fn empty(s: &mut State) {
  s.document = Document::new(None, String::new());
}

fn settings(s: &mut State) {
  s.setting = Some(Setting::Folder);
}

fn update(s: &mut State) {
  s.upgrade = Some("0.3.0".into());
}

fn writing(_s: &mut State) {}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn scenes() {
    for (_, scene) in SCENES {
      TestApp::scene(*scene).shown("bar");
    }

    TestApp::scene(State::show)
      .document(Some("Still water"), STILL_WATER)
      .entries(&[
        Entry::Note("Harbour walk".parse().unwrap()),
        Entry::Note("Letters/To Mara".parse().unwrap()),
        Entry::Note("Reading".parse().unwrap()),
      ]);
  }
}
