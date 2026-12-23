use super::*;

pub(crate) enum Reply {
  Checked {
    modified: Option<SystemTime>,
    name: Name,
  },
  Configured {
    result: Result,
  },
  Found {
    result: nagi_library::Result<Vec<Hit>>,
    serial: u64,
  },
  Loaded {
    modified: Option<SystemTime>,
    name: Name,
    result: nagi_library::Result<String>,
  },
  Opened {
    launch: Launch,
  },
  Saved {
    modified: Option<SystemTime>,
    name: Name,
    result: nagi_library::Result,
  },
  Scanned {
    epoch: u64,
    result: nagi_library::Result<Library>,
  },
  Trashed {
    result: nagi_library::Result,
  },
}
