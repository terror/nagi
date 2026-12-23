use super::*;

#[derive(
  Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize,
)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Appearance {
  Dark,
  Light,
  #[default]
  System,
}

impl Appearance {
  pub(crate) const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];

  pub(crate) fn dark(self, system: bool) -> bool {
    match self {
      Self::Dark => true,
      Self::Light => false,
      Self::System => system,
    }
  }

  pub(crate) fn title(self) -> &'static str {
    match self {
      Self::Dark => "Dark",
      Self::Light => "Light",
      Self::System => "System",
    }
  }
}
