use super::*;

pub(crate) enum Reply {
  Loaded {
    name: Name,
    result: nagi_library::Result<String>,
  },
  Saved {
    name: Name,
    result: nagi_library::Result,
  },
  Scanned {
    result: nagi_library::Result<Library>,
  },
  Trashed {
    result: nagi_library::Result,
  },
}
