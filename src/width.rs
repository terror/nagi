use super::*;

#[derive(
  Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize,
)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Width {
  Narrow,
  #[default]
  Regular,
  Wide,
}

impl Width {
  pub(crate) const ALL: [Self; 3] = [Self::Narrow, Self::Regular, Self::Wide];

  pub(crate) fn measure(self) -> f32 {
    match self {
      Self::Narrow => 520.0,
      Self::Regular => 620.0,
      Self::Wide => 760.0,
    }
  }

  pub(crate) fn title(self) -> &'static str {
    match self {
      Self::Narrow => "Narrow",
      Self::Regular => "Regular",
      Self::Wide => "Wide",
    }
  }
}
