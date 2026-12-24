use super::*;

pub(crate) struct Disk {
  pending: usize,
  receiver: Receiver<Reply>,
  sender: Sender<Request>,
  waker: Arc<Mutex<Option<Waker>>>,
}

impl Disk {
  const THREAD: &str = "nagi-disk";

  pub(crate) fn idle(&self) -> bool {
    self.pending == 0
  }

  pub(crate) fn new() -> Self {
    let (sender, requests) = mpsc::channel::<Request>();

    let (replies, receiver) = mpsc::channel::<Reply>();

    let waker = Arc::new(Mutex::new(None::<Waker>));

    let wake = waker.clone();

    thread::Builder::new()
      .name(Self::THREAD.into())
      .spawn(move || {
        let mut home = None;

        for request in requests {
          if replies.send(request.run(&mut home)).is_err() {
            break;
          }

          let waker = wake.lock().unwrap().clone();

          if let Some(waker) = waker {
            waker();
          }
        }
      })
      .unwrap();

    Self {
      pending: 0,
      receiver,
      sender,
      waker,
    }
  }

  pub(crate) fn next(&mut self) -> Option<Reply> {
    let reply = self.receiver.try_recv().ok()?;

    self.pending -= 1;

    Some(reply)
  }

  pub(crate) fn send(&mut self, request: Request) {
    if self.sender.send(request).is_ok() {
      self.pending += 1;
    }
  }

  pub(crate) fn wait(&mut self) -> Option<Reply> {
    if self.pending == 0 {
      return None;
    }

    let Ok(reply) = self.receiver.recv() else {
      self.pending = 0;
      return None;
    };

    self.pending -= 1;

    Some(reply)
  }

  pub(crate) fn wake(&self, waker: Waker) {
    *self.waker.lock().unwrap() = Some(waker);
  }
}
