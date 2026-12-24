use super::*;

pub(crate) struct Update {
  announced: bool,
  service: UpdaterService,
  ticket: Option<Ticket>,
}

impl Update {
  const ARTIFACT: &str = "nagi";
  const BUNDLE: &str = "io.github.terror.nagi";
  const FEED: &str =
    "https://github.com/terror/nagi/releases/latest/download/latest.json";
  const INTERVAL: Duration = Duration::from_hours(6);
  const KEY: &str =
    "3822dc1dfc55f722fe253d94e4e2b140864dd610ad3b174c42b1b2e340ac29d4";
  const RESTART: &str = "NAGI_UPDATE_RESTART";

  fn consent(&mut self) {
    if let Some(attempt) = self.service.pending_quit_consent() {
      self.service.approve_quit(attempt);
    }
  }

  fn key(hex: &str) -> Option<[u8; 32]> {
    let mut key = [0; 32];

    if hex.len() != 64 || !hex.is_ascii() {
      return None;
    }

    for (i, byte) in key.iter_mut().enumerate() {
      *byte = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok()?;
    }

    Some(key)
  }

  pub(crate) fn leaving(&mut self) -> bool {
    self.service.take_handoff_quit()
  }

  pub(crate) fn new(handle: AppHandle<State>) -> Option<Self> {
    let (feed, key) = Self::source()?;

    let exe = env::current_exe().ok()?;

    let config = UpdaterConfig {
      bundle_id: Self::BUNDLE.into(),
      check_interval: Self::INTERVAL,
      install_on_quit: true,
      trust: TrustPolicy {
        ed25519_public_keys: vec![key],
        ..TrustPolicy::default()
      },
      ..UpdaterConfig::new(State::NAME, env!("CARGO_PKG_VERSION"))
    };

    let store = Arc::new(FileUpdateStore::new(
      default_updates_dir(Self::BUNDLE).join("updater-store.json"),
    ));

    let platform = {
      let config = config.clone();
      let store = store.clone();

      move || {
        let feed = StaticJsonFeed::new(feed).with_expected_identity(
          config.app_slug.clone(),
          Self::ARTIFACT,
          config.feed_channel.clone(),
        );

        let engine = UpdateEngine::new(
          config.clone(),
          Arc::new(feed),
          Arc::new(UreqTransport::new()),
          store,
        );

        MacPlatform::with_engine(
          &exe,
          config,
          MacUpdateConfig {
            auto_install_env: cfg!(debug_assertions)
              .then(|| Self::RESTART.into()),
            ..MacUpdateConfig::default()
          },
          Arc::new(engine),
          Arc::new(DefaultHooks),
        )
        .map(|platform| Arc::new(platform) as Arc<dyn Platform>)
      }
    };

    let waker = Arc::new(move || {
      handle.update(State::updated);
    });

    Some(Self {
      announced: false,
      service: UpdaterService::start(
        &config,
        Box::new(platform),
        Some(store),
        None,
        None,
        Some(waker),
      ),
      ticket: None,
    })
  }

  pub(crate) fn poll(&mut self) -> Option<Result<String, String>> {
    self.service.poll();

    self.consent();

    if let Some(ticket) = self.ticket
      && let Some(answer) = self.service.take_answer(ticket)
    {
      self.ticket = None;

      if let Answer::Installed(Err(error)) = answer {
        return Some(Err(error));
      }
    }

    match &self.service.snapshot().state {
      View::Ready(version) if !mem::replace(&mut self.announced, true) => {
        Some(Ok(version.clone()))
      }
      _ => None,
    }
  }

  pub(crate) fn quit(&mut self) {
    self.service.quitting();
    self.service.finish_quit();
  }

  pub(crate) fn restart(&mut self) {
    self.ticket = Some(self.service.install());
    self.consent();
  }

  fn source() -> Option<(String, [u8; 32])> {
    let (feed, key) = if cfg!(debug_assertions) {
      (
        env::var("NAGI_UPDATE_FEED").ok()?,
        env::var("NAGI_UPDATE_KEY").ok()?,
      )
    } else {
      (Self::FEED.into(), Self::KEY.into())
    };

    Some((feed, Self::key(&key)?))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn key() {
    #[track_caller]
    fn case(hex: &str, expected: Option<[u8; 32]>) {
      assert_eq!(Update::key(hex), expected);
    }

    case(&"0f".repeat(32), Some([15; 32]));
    case(
      Update::KEY,
      Some([
        56, 34, 220, 29, 252, 85, 247, 34, 254, 37, 61, 148, 228, 226, 177, 64,
        134, 77, 214, 16, 173, 59, 23, 76, 66, 177, 178, 227, 64, 172, 41, 212,
      ]),
    );
    case(&"0f".repeat(31), None);
    case(&"0g".repeat(32), None);
    case(&"é".repeat(32), None);
  }
}
