use super::*;

#[derive(Debug, PartialEq)]
pub(crate) enum Storage {
  Broken(String),
  File(Utf8PathBuf),
  Memory,
}
