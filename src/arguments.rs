use super::*;

#[derive(Parser)]
#[command(about, version)]
pub(crate) struct Arguments {
  #[arg(
    env = "NAGI_LIBRARY",
    help = "Keep notes in <DIRECTORY>",
    long,
    value_name = "DIRECTORY"
  )]
  library: Option<Utf8PathBuf>,
  #[arg(allow_hyphen_values = true, hide = true, trailing_var_arg = true)]
  rune: Vec<String>,
}

impl Arguments {
  const ICON: &[u8] = include_bytes!("../assets/icon.png");
  const LIBRARY: &str = "Notes";
  const SETTINGS: &str = "nagi/settings.toml";

  fn bundled() -> bool {
    env::current_exe().is_ok_and(|path| {
      path
        .parent()
        .is_some_and(|directory| directory.ends_with("Contents/MacOS"))
    })
  }

  pub(crate) fn run(self) -> Result {
    let Self { library, rune } = self;

    let app = App::new(AppSpec::<State> {
      families: typography::FAMILIES,
      fonts: typography::FONTS,
      min_size: Some((480.0, 320.0)),
      poll: Some(State::poll),
      scenes: scene::SCENES,
      setup: Some(State::setup),
      ..AppSpec::new(State::NAME, (880.0, 720.0), State::demo, view::view)
    })
    .on_key_capture(State::key)
    .on_focus(State::focus)
    .on_quit(State::quit)
    .on_quit_request(State::quitting)
    .on_ready(|_| {
      if !Self::bundled()
        && let Err(error) = set_app_icon(Self::ICON)
      {
        eprintln!("failed to set app icon: {error}");
      }
    })
    .chrome(Chrome {
      drag_regions: true,
      full_size_content: true,
      traffic_lights: Some((18.0, 18.0)),
    })
    .centered();

    let app = if rune.is_empty() {
      let fallback =
        Self::unicode(env::home_dir().context(error::HomeDirectory)?)?
          .join(Self::LIBRARY);

      let path =
        Self::unicode(dirs::config_dir().context(error::ConfigDirectory)?)?
          .join(Self::SETTINGS);

      #[cfg(target_os = "macos")]
      let handle = app.handle();

      app.init_send(
        move || Launch::configured(library, fallback, path),
        move |launch| {
          let state = State::new(launch);

          #[cfg(target_os = "macos")]
          let state = state.updating(handle);

          state
        },
      )
    } else {
      app
    };

    app.args(rune).run();

    Ok(())
  }

  fn unicode(path: PathBuf) -> Result<Utf8PathBuf> {
    Utf8PathBuf::from_path_buf(path)
      .map_err(|path| error::PathUnicode { path }.build())
  }
}
