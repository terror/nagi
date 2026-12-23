set dotenv-load

export EDITOR := 'nvim'

default:
  just --list

alias f := fmt
alias r := run
alias t := test

[group: 'dev']
app *args:
  bin/app {{ args }}

[group: 'test']
bench *args:
  cargo bench --workspace {{ args }}

[group: 'dev']
build:
  cargo build

[group: 'release']
bump version:
  cargo set-version --workspace {{ version }}

[group: 'check']
check: fmt-check clippy forbid test

[group: 'check']
ci: check
  cargo update --locked --package nagi
  shellcheck bin/*

[group: 'check']
clippy:
  cargo clippy --workspace --all-targets -- --deny warnings

[group: 'format']
fmt:
  cargo fmt --all

[group: 'format']
fmt-check:
  cargo fmt --all -- --check

[group: 'check']
forbid:
  bin/forbid

[group: 'release']
publish:
  bin/publish

[group: 'dev']
run *args:
  cargo run {{ args }}

[group: 'dev']
screenshot:
  bin/screenshot

[group: 'test']
test:
  cargo nextest run --workspace

[group: 'release']
test-release-workflow:
  git tag --force test-release
  git push --force origin test-release

[group: 'test']
test-update:
  bin/test-update

[group: 'dev']
watch +COMMAND='test':
  cargo watch --clear --exec "{{COMMAND}}"
