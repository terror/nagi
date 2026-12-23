use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum Error {
  #[snafu(display("failed to get config directory"))]
  ConfigDirectory { backtrace: Option<Backtrace> },
  #[snafu(display("failed to get home directory"))]
  HomeDirectory { backtrace: Option<Backtrace> },
  #[snafu(display("path `{}` is not valid unicode", path.display()))]
  PathUnicode {
    backtrace: Option<Backtrace>,
    path: PathBuf,
  },
  #[snafu(display("failed to parse settings `{path}`"))]
  SettingsParse {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: toml::de::Error,
  },
  #[snafu(display("failed to read settings `{path}`"))]
  SettingsRead {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display("failed to serialize settings"))]
  SettingsSerialize {
    backtrace: Option<Backtrace>,
    source: toml::ser::Error,
  },
  #[snafu(display("failed to write settings `{path}`"))]
  SettingsWrite {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
}
