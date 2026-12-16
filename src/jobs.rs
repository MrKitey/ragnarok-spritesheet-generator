use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::Arc;

/// Work counter shared between a worker thread and the UI.
#[derive(Default)]
pub struct Progress {
    pub done: AtomicUsize,
    pub total: AtomicUsize,
}

impl Progress {
    pub fn set_total(&self, n: usize) {
        self.total.store(n, Ordering::Relaxed);
    }

    pub fn step(&self) {
        self.done.fetch_add(1, Ordering::Relaxed);
    }

    /// (done, total)
    pub fn get(&self) -> (usize, usize) {
        (
            self.done.load(Ordering::Relaxed),
            self.total.load(Ordering::Relaxed),
        )
    }
}

pub struct BusyJob<T> {
    rx: Receiver<T>,
    pub label: String,
    pub progress: Arc<Progress>,
}

impl<T> BusyJob<T> {
    pub fn start(label: impl Into<String>) -> (Self, Sender<T>) {
        let (tx, rx) = mpsc::channel();
        let label = label.into();
        let progress = Arc::new(Progress::default());
        (Self { rx, label, progress }, tx)
    }

    pub fn try_poll(&self) -> Result<T, TryRecvError> {
        self.rx.try_recv()
    }
}
