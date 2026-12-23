use {
  camino::{Utf8Path, Utf8PathBuf},
  snafu::{ResultExt, Snafu},
  std::{
    backtrace::Backtrace,
    cmp::Reverse,
    fmt::{self, Display, Formatter},
    fs::{self, File},
    io::{self, Write},
    iter,
    ops::Range,
    str::FromStr,
    time::SystemTime,
  },
};

pub use self::{
  error::Error, hit::Hit, library::Library, name::Name, name_error::NameError,
  needle::Needle, note::Note, query::Query,
};

mod error;
mod hit;
mod library;
mod name;
mod name_error;
mod needle;
mod note;
mod query;

pub type Result<T = (), E = Error> = std::result::Result<T, E>;
