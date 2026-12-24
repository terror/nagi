AGENTS.md
=========

nagi is a native note taking application built on Rune. The page is the whole
interface, the switcher is the whole library, and a directory of Markdown files
is the whole database. It has no users yet: no backwards compatibility and no
fallbacks.

Map
---

| Path | Owns |
| --- | --- |
| `crates/nagi-markdown` | `Markup`: styles Markdown in place, a line at a time, rescans only the lines an edit touches, and says where each code block is. No IO, no dependencies. |
| `crates/nagi-library` | `Library`: a directory of `.md` files as notes, `Name`, the fuzzy `Query`, the `Needle` that finds text whatever its case, atomic writes, and the `.trash` folder deleted notes move to. No UI. |
| `src/` | The Rune app: `State`, `Document`, `Switcher`, `Settings`, `Syntax`, which colours code blocks and picks out the Mermaid ones, `Vim`, which reads keys as Vim does and knows only `TextEdit`, the `Disk` worker, `Update`, which keeps the macOS app current, `view.rs`, `scene.rs`, and `TestApp`, which drives it headlessly. `main.rs` only calls `nagi::run`. |
| `assets/` | `Info.plist` for the macOS bundle, and the Atkinson Hyperlegible fonts the binary embeds, with their licence. |
| `benches/`, `crates/nagi-markdown/benches/` | Criterion benchmarks for the numbers under Performance. |
| `tests/integration.rs` | Runs the real binary: its scenes and a headless render. |
| `bin/` | `app` runs the app inside a macOS bundle; `forbid` fails on forbidden words; `screenshot` renders the README's picture from the scenes; `package`, `manifest`, `release` and `publish` build, sign, upload and tag a release; `sign` runs Rune's `rune-update-sign`; `test-update` has the app update itself from a local feed. |
| `www/` | The site: a page and a changelog built with Vite, React and Tailwind, deployed to GitHub Pages by `.github/workflows/web.yaml`. Its stills in `public/media` are the `writing` and `switcher` scenes at 880x840, in both themes. |

Layers
------

```
markdown, library <- nagi
```

No other edge between crates is allowed.

Invariants
----------

| # | Invariant | Enforced by |
| --- | --- | --- |
| 1 | The UI thread never reads or writes a file. `State` sends `Request`s to `Disk`, one worker thread that runs them in order, and applies each `Reply` in `poll`. The first scan and read, and the read of the settings file, run in `Launch`, on Rune's init thread. | `Request::run` is the only caller of `Library::read`, `Library::write` and `Settings::save` outside `Launch` |
| 2 | A note is replaced only by a synced temporary file renamed over it. A new name never replaces a file that appeared meanwhile, and a note that changed on disk since it was read is never replaced: the page's version is saved beside it under a numbered name. | `Library::write`, `Library::unchanged`, `library::tests::write`, `state::tests::collision`, `state::tests::watching` |
| 3 | Every edit is saved without being asked: half a second after the last keystroke, and at once on switching notes, losing focus and quitting. | `state::tests::flushing`, `creating`, `naming` |
| 4 | Styling never changes the text. Markdown stays as typed; `Markup` only yields ranges that become Rune spans. | `Decorations` takes `&Markup` and returns spans |
| 5 | Styling is per line. Only an open code fence crosses lines, and `Markup::update` equals a full scan. | `markup::tests::update` (2000 random edits) |
| 6 | A keystroke costs the same whatever the size of the note: past 96 KiB only a 96 KiB window around the viewport is styled, and code is coloured only within 6 KiB of it, in blocks of at most 8 KiB. At most 16 Mermaid diagrams are drawn, and one being typed in is drawn again only when the note is saved. | `Document::window`, `Syntax::update`, `view::tests::windowing`, `view::tests::tinting`, `benches/keystroke.rs` |
| 7 | Scenes and tests never touch a real library or the real settings file. Any Rune tooling flag starts the app from `State::demo`, in a temporary directory and with no settings file. | `Arguments::run`, `TestApp` |
| 8 | The only thing nagi asks the network for is its own next version, and only on macOS, inside a bundle. A release build installs nothing but an archive whose manifest is signed by the key in `Update::KEY`; a debug build updates only from `NAGI_UPDATE_FEED`; scenes and tests start no updater. | `Update::source`, `Arguments::run`, `bin/test-update` |

Commands
--------

```sh
just check   # fmt, clippy, forbidden words, tests (nextest)
just ci      # check, the lockfile and shellcheck
just bench   # the criterion benchmarks
just run     # the app, on ~/Notes (or --library DIRECTORY, or NAGI_LIBRARY)
just app     # the app inside a macOS bundle
```

A still of a scene, with no window:

```sh
target/debug/nagi --scene writing --size 880x720 --scale 2 --theme dark --snap out.png
```

`nagi --list-scenes` names the scenes.

Performance
-----------

Performance is a feature. Measured with `just bench` in a release build; a
keystroke to its frame runs the real key handler, view, layout and paint
recording in a headless runtime, without presenting to the GPU.

| Measure | Now | Budget |
| --- | --- | --- |
| A keystroke to its frame, 10 KiB note | 0.13 ms | 0.5 ms |
| A keystroke to its frame, 100 KiB note | 1.1 ms | 2 ms |
| A keystroke to its frame, 1 MiB note | 1.5 ms | 3 ms |
| A keystroke to its frame, 100 KiB of code | 1.0 ms | 2 ms |
| `Markup::update`, one character in 1 MiB | 0.15 ms | 0.5 ms |
| `Markup::new`, 1 MiB | 10 ms | 20 ms |
| The warm test suite | 1.4 s | 3 s |

Run `just bench` before and after any change to `nagi-markdown`, `view.rs`,
`Decorations` or anything else a keystroke runs, and report both. Work that
grows with the note belongs off the keystroke path or inside
`Document::window`.

Changes
-------

| Change | Do |
| --- | --- |
| Docs, tooling | `just forbid`, and shellcheck for `bin/` |
| The site | In `www/`: `bun run format-check`, `bun run lint` and `bun run build` |
| Copy, styling | `just check`; a still of the scene it shows in |
| Behaviour | A `TestApp` test in the same commit; `just check` |
| `Update`, `bin/package`, `bin/manifest` | `just test-update` on a Mac |
| `Markup`, `Scanner`, `Library` | Failing test first; `just check`; `just bench` for the keystroke path |
| A new crate or dependency edge | Update Layers; ask first |

Testing
-------

Every change needs proof that it works; not every change needs a new test.
Commit a new test only when it catches a realistic regression that types,
clippy and the existing tests would miss. Extend an existing test or `case`
table before adding one, and test at the cheapest layer that fails before the
fix: `nagi-markdown` or `nagi-library`, then `TestApp`, then
`tests/integration.rs`.

Tests are deterministic:

- `TestApp::settle` saves what is due and waits for the `Disk` worker to
  answer. No sleeps, polling loops or wall-clock time in test code.
- Each test owns a temporary library.
- Layout assertions use fixed line heights, so they hold whatever font the
  machine has.
- `#[ignore]` is only for quarantines.

A test that hangs is reported `SLOW` at 4 s and killed at 8 s.
`.agents/skills/record-demo` records the app for a pull request;
`.agents/skills/release` cuts a release;
`.agents/skills/test-audit` finds and removes low-value tests;
`.agents/skills/test-performance` profiles and speeds up the suite.

Style
-----

- snafu errors with context selectors; one type per file; one `use {}` in
  `lib.rs`, inherited with `use super::*`.
- Validated newtypes with `FromStr` at boundaries.
- No comments. Items in alphabetical order (clippy enforces it) and a blank
  line between items (rustfmt does not add it).
- Tests are white-box and minimal: `foo`/`bar` values, whole-value and exact
  error-message assertions, `case` functions for tables.

Rules
-----

- Never edit `Cargo.toml` dependencies by hand; use `cargo add`.
- Never read or write `~/Notes` from a test, a scene or a benchmark.
- No sidebar, no toolbar and no new setting without asking first: what is
  left out is the design.
