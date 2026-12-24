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
    epoch: u64,
    modified: Option<SystemTime>,
    name: Name,
    result: nagi_library::Result<String>,
  },
  Opened {
    launch: Launch,
  },
  Saved {
    document: u64,
    forked: bool,
    modified: Option<SystemTime>,
    name: Name,
    previous: Option<Name>,
    result: nagi_library::Result<Name>,
  },
  Scanned {
    epoch: u64,
    result: nagi_library::Result<Library>,
  },
  Trashed {
    result: nagi_library::Result,
  },
}
