use {
  self::{
    appearance::Appearance, arguments::Arguments, changes::Changes,
    command::Command, decorations::Decorations, disk::Disk, document::Document,
    entry::Entry, error::Error, find::Find, font::Font, home::Home,
    launch::Launch, leaving::Leaving, opening::Opening, overlay::Overlay,
    palette::Palette, place::Place, reply::Reply, report::Report,
    request::Request, save::Save, setting::Setting, settings::Settings,
    size::Size, size_error::SizeError, state::State, storage::Storage,
    switcher::Switcher, title::Title, upgrade::Upgrade, width::Width,
  },
  camino::{FromPathBufError, Utf8Path, Utf8PathBuf},
  clap::Parser,
  nagi_library::{Hit, Library, Name, Needle, Query},
  nagi_markdown::{Markup, Style},
  rune::{
    App, AppSpec, CaretStyle, Chrome, Color, Cx, El, Env, Family,
    FileDialogOptions, Key, KeyEvent, LocalTime, Mods, QuitResponse, Runtime,
    ScrollSpec, Span, TextDecoration, TextEdit, TextHighlight, TextStyle, Tx,
    WakeKey, Waker, col, el, handoff::Handoff, row, set_app_icon, text,
    text_input,
  },
  serde::{Deserialize, Serialize},
  snafu::{ErrorCompat, OptionExt as _, ResultExt, Snafu},
  std::{
    backtrace::{Backtrace, BacktraceStatus},
    collections::BTreeMap,
    env,
    fmt::{self, Display, Formatter},
    fs::{self, File},
    io::{self, Write},
    iter, mem,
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
use self::test_app::TestApp;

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

mod appearance;
mod arguments;
mod bench;
mod changes;
mod command;
mod decorations;
mod disk;
mod document;
mod entry;
mod error;
mod find;
mod font;
mod home;
mod launch;
mod leaving;
mod opening;
mod overlay;
mod palette;
mod place;
mod reply;
mod report;
mod request;
mod save;
mod scene;
mod setting;
mod settings;
mod size;
mod size_error;
mod state;
mod storage;
mod switcher;
#[cfg(test)]
mod test_app;
mod title;
mod typography;
#[cfg(target_os = "macos")]
mod update;
mod upgrade;
mod view;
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
