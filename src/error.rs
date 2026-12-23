use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum Error {
  #[snafu(display("failed to get home directory"))]
  HomeDirectory { backtrace: Option<Backtrace> },
  #[snafu(display("home directory `{}` is not valid unicode", path.display()))]
  HomeDirectoryUnicode {
    backtrace: Option<Backtrace>,
    path: PathBuf,
  },
}
