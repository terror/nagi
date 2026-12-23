use {
  self::{delimiter::Delimiter, fence::Fence, line::Line, scanner::Scanner},
  std::ops::{BitOr, BitOrAssign, Range},
};

pub use self::{block::Block, markup::Markup, run::Run, style::Style};

mod block;
mod delimiter;
mod fence;
mod line;
mod markup;
mod run;
mod scanner;
mod style;
