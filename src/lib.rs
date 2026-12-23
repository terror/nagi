use {
  self::{
    arguments::Arguments, command::Command, decorations::Decorations,
    disk::Disk, document::Document, entry::Entry, error::Error, find::Find,
    launch::Launch, palette::Palette, reply::Reply, report::Report,
    request::Request, state::State, switcher::Switcher,
  },
  camino::Utf8PathBuf,
  clap::Parser,
  nagi_library::{Hit, Library, Name, Query},
  nagi_markdown::{Markup, Style},
  rune::{
    App, AppSpec, CaretStyle, Chrome, Color, Cx, El, Env, Family, Key,
    KeyEvent, LineFill, Mods, Runtime, ScrollSpec, Span, TextDecoration,
    TextEdit, TextHighlight, TextStyle, Tx, WakeKey, Waker, col, el, row, text,
    text_input,
  },
  snafu::{ErrorCompat, OptionExt as _, Snafu},
  std::{
    backtrace::{Backtrace, BacktraceStatus},
    env,
    fmt::{self, Display, Formatter},
    fs::{self, File},
    io::{self, Write},
    mem,
    ops::Range,
    path::PathBuf,
    process::ExitCode,
    sync::{
      Arc, Mutex,
      mpsc::{self, Receiver, Sender},
    },
    thread,
    time::{Duration, SystemTime},
  },
  tempfile::TempDir,
};

#[cfg(test)]
use {self::test_app::TestApp, camino::Utf8Path};

pub use self::bench::Bench;

mod arguments;
mod bench;
mod command;
mod decorations;
mod disk;
mod document;
mod entry;
mod error;
mod find;
mod launch;
mod palette;
mod reply;
mod report;
mod request;
mod scene;
mod state;
mod switcher;
#[cfg(test)]
mod test_app;
mod typography;
mod view;

type Result<T = (), E = Error> = std::result::Result<T, E>;

pub fn run() -> ExitCode {
  if let Err(error) = Arguments::parse().run() {
    eprintln!("error: {error}");

    let causes = error.iter_chain().skip(1).collect::<Vec<_>>();

    for (i, cause) in causes.iter().enumerate() {
      eprintln!(
        "       {}─ {cause}",
        if i == causes.len() - 1 { '└' } else { '├' },
      );
    }

    if let Some(backtrace) = ErrorCompat::backtrace(&error)
      && backtrace.status() == BacktraceStatus::Captured
    {
      eprintln!();
      eprintln!("backtrace:");
      eprintln!("{backtrace}");
    }

    return ExitCode::FAILURE;
  }

  ExitCode::SUCCESS
}
