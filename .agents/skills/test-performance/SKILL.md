---
name: test-performance
description: Profile nagi's test suite and benchmarks and make them faster without losing coverage. Use when the suite, `just check` or CI feels slow, when a test is reported SLOW, or when a budget in AGENTS.md is at risk.
---

# Test performance

## Baseline first

Measure before changing anything, on a quiet machine, and repeat each
measurement twice; a difference smaller than the run-to-run spread is no
difference.

- Whole suite, warm: `cargo build --tests --workspace`, then
  `time cargo nextest run --workspace`.
- Per test: `NEXTEST_EXPERIMENTAL_LIBTEST_JSON=1 cargo nextest run
  --workspace --message-format libtest-json-plus`, keep the `ok` events and
  sort by `exec_time`.
- Build versus run: `cargo build --tests --workspace --timings` shows where
  compile time goes; the HTML report lands in `target/cargo-timings`. Rune is
  most of a cold build.
- The keystroke path: `just bench`, against the table in AGENTS.md under
  Performance.
- `just check` end to end with `time`.

## Usual causes in nagi

- Tests that start the real binary in `tests/integration.rs` where a
  `TestApp` test would show the same behaviour. Each costs about a second.
- A large note built per test. `view::tests::windowing` needs one over
  96 KiB; nothing else should.
- Waiting on the `Disk` worker more often than the assertion needs.
  `TestApp::settle` blocks on a real `fsync`.
- Work in `view` or `Decorations` that grows with the note rather than with
  `Document::window`. It slows every `TestApp` frame and every keystroke.

## Changing tests

- Keep every guarantee. Moving a check to a cheaper layer is fine when the
  cheaper test fails on the same break; prove it with a deliberate break.
- Never trade determinism for speed: no shorter timeouts as a fix, no
  retries.
- Production code may gain an injected interval or clock; it must not gain a
  test-only branch.

## Report

| Measure | Before | After |
| --- | --- | --- |
| Suite wall time | | |
| Slowest test | | |
| A keystroke to its frame, 1 MiB | | |
| `just check` | | |

Then list what changed and why each guarantee still holds.
