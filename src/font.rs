use super::*;

#[derive(
  Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize,
)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Font {
  Mono,
  #[default]
  Sans,
  Serif,
}

impl Font {
  pub(crate) const ALL: [Self; 3] = [Self::Sans, Self::Serif, Self::Mono];

  pub(crate) fn family(self) -> Family {
    match self {
      Self::Mono => Family::SystemMono,
      Self::Sans => typography::FAMILY,
      Self::Serif => Family::Named("Charter, Iowan Old Style, Georgia"),
    }
  }

  pub(crate) fn title(self) -> &'static str {
    match self {
      Self::Mono => "Mono",
      Self::Sans => "Sans",
      Self::Serif => "Serif",
    }
  }
}
