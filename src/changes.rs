#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Changes {
  Due(f64),
  Refused(f64),
  Saved,
}

impl Changes {
  pub(crate) fn due(self) -> Option<f64> {
    match self {
      Self::Due(due) | Self::Refused(due) => Some(due),
      Self::Saved => None,
    }
  }

  pub(crate) fn edited(self, due: f64) -> Self {
    match self {
      Self::Due(_) | Self::Saved => Self::Due(due),
      Self::Refused(_) => Self::Refused(due),
    }
  }
}
