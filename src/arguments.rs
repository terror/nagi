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

  fn home() -> Result<Utf8PathBuf> {
    let home = env::home_dir().context(error::HomeDirectory)?;

    Utf8PathBuf::from_path_buf(home)
      .map_err(|path| error::HomeDirectoryUnicode { path }.build())
  }

  pub(crate) fn run(self) -> Result {
    let Self { library, rune } = self;

    let app = App::new(AppSpec::<State> {
      min_size: Some((480.0, 320.0)),
      poll: Some(State::poll),
      scenes: scene::SCENES,
      setup: Some(State::setup),
      ..AppSpec::new(State::NAME, (880.0, 720.0), State::demo, view::view)
    })
    .on_key_capture(State::key)
    .on_focus(State::focus)
    .on_quit(State::quit)
    .on_ready(|_| {
      if let Err(error) = set_app_icon(Self::ICON) {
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
      let root = match library {
        None => Self::home()?.join(Self::LIBRARY),
        Some(root) => root,
      };

      app.init_send(move || Launch::new(root), State::new)
    } else {
      app
    };

    app.args(rune).run();

    Ok(())
  }
}
