use {
  self::{delimiter::Delimiter, fence::Fence, line::Line, scanner::Scanner},
  std::ops::{BitOr, BitOrAssign, Range},
};

pub use self::{markup::Markup, run::Run, style::Style};

mod delimiter;
mod fence;
mod line;
mod markup;
mod run;
mod scanner;
mod style;
