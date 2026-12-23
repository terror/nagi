use super::*;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(into = "u8", try_from = "u8")]
pub(crate) struct Size(u8);

impl Size {
  const DEFAULT: u8 = 17;
  pub(crate) const MAX: u8 = 22;
  pub(crate) const MIN: u8 = 14;

  pub(crate) fn points(self) -> f32 {
    f32::from(self.0)
  }
}

impl Default for Size {
  fn default() -> Self {
    Self(Self::DEFAULT)
  }
}

impl From<Size> for u8 {
  fn from(size: Size) -> Self {
    size.0
  }
}

impl TryFrom<u8> for Size {
  type Error = SizeError;

  fn try_from(size: u8) -> Result<Self, Self::Error> {
    if (Self::MIN..=Self::MAX).contains(&size) {
      Ok(Self(size))
    } else {
      Err(SizeError { size })
    }
  }
}
