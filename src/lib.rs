use {
  self::{
    action::Action, appearance::Appearance, arguments::Arguments,
    change::Change, class::Class, command::Command, decorations::Decorations,
    diagram::Diagram, disk::Disk, document::Document, entry::Entry,
    error::Error, find::Find, font::Font, launch::Launch, lexed::Lexed,
    mode::Mode, motion::Motion, object::Object, opening::Opening,
    operator::Operator, palette::Palette, parse::Parse, place::Place,
    recording::Recording, register::Register, reply::Reply, report::Report,
    request::Request, response::Response, setting::Setting, settings::Settings,
    size::Size, size_error::SizeError, state::State, str_ext::StrExt,
    switcher::Switcher, syntax::Syntax, target::Target, tint::Tint, vim::Vim,
    width::Width,
  },
  camino::{Utf8Path, Utf8PathBuf},
  clap::Parser,
  nagi_library::{Hit, Library, Name, Needle, Query},
  nagi_markdown::{Markup, Style},
  rune::{
    App, AppSpec, CaretStyle, Chrome, Color, Cx, El, Env, Family,
    FileDialogOptions, Key, KeyEvent, LineFill, Mods, Runtime, ScrollSpec,
    Span, TextDecoration, TextEdit, TextHighlight, TextStyle, Tx, WakeKey,
    Waker, col, el, handoff::Handoff, memo, row, text, text_input,
  },
  rune_highlights::{Highlighter, Lang, Token},
  rune_mermaid::DiagramStyle,
  rune_unicode::{graphemes, next_grapheme_boundary, prev_grapheme_boundary},
  serde::{Deserialize, Serialize},
  snafu::{ErrorCompat, OptionExt as _, ResultExt, Snafu},
  std::{
    backtrace::{Backtrace, BacktraceStatus},
    cmp::Ordering,
    collections::BTreeMap,
    env,
    fmt::{self, Display, Formatter},
    fs::{self, File},
    io::{self, Write},
    iter::{self, Peekable},
    mem,
    ops::Range,
    path::PathBuf,
    process::ExitCode,
    str::Chars,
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
use {self::test_app::TestApp, std::slice};

#[cfg(target_os = "macos")]
use {
  self::update::Update,
  rune::AppHandle,
  rune_update::{
    config::UpdaterConfig,
    engine::UpdateEngine,
    feed::StaticJsonFeed,
    hooks::DefaultHooks,
    machine::View,
    macos::{MacPlatform, MacUpdateConfig, receipt::default_updates_dir},
    platform::Platform,
    service::{Answer, Ticket, UpdaterService},
    store::FileUpdateStore,
    transport::UreqTransport,
    trust::TrustPolicy,
  },
};

pub use self::bench::Bench;

mod action;
mod appearance;
mod arguments;
mod bench;
mod change;
mod class;
mod command;
mod decorations;
mod diagram;
mod disk;
mod document;
mod entry;
mod error;
mod find;
mod font;
mod launch;
mod lexed;
mod mode;
mod motion;
mod object;
mod opening;
mod operator;
mod palette;
mod parse;
mod place;
mod recording;
mod register;
mod reply;
mod report;
mod request;
mod response;
mod scene;
mod setting;
mod settings;
mod size;
mod size_error;
mod state;
mod str_ext;
mod switcher;
mod syntax;
mod target;
#[cfg(test)]
mod test_app;
mod tint;
mod typography;
#[cfg(target_os = "macos")]
mod update;
mod view;
mod vim;
mod width;

type Result<T = (), E = Error> = std::result::Result<T, E>;

pub fn run() -> ExitCode {
  #[cfg(target_os = "macos")]
  rune_update::apply::run_if_asked(|| None);

  Handoff::new().init();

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
