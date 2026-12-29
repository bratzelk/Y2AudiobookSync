//! Optional standalone download queue. Reborn itself keeps its single-download flow.
use super::{row, AppModel, Book, Item, Page, RowKind, Screen, Ui};

pub const FILTER: &str = "abs_downloads";

pub enum State {
    Waiting,
    Active {
        request: u64,
        bytes: u64,
        total: u64,
    },
    Failed(String),
    Saved,
}

pub struct Download {
    pub book: Book,
    pub state: State,
    pub cover: Option<u64>,
}

impl Download {
    pub fn pending(&self) -> bool {
        matches!(self.state, State::Waiting | State::Active { .. })
    }

    pub fn label(&self) -> String {
        match self.state {
            State::Waiting => "Queued".into(),
            State::Active { total: 0, .. } => "Starting…".into(),
            State::Active { bytes, total, .. } => {
                format!("Downloading · {}%", bytes.saturating_mul(100) / total)
            }
            State::Saved => "Downloaded".into(),
            State::Failed(_) => "Failed".into(),
        }
    }
}

#[derive(Default)]
pub struct Queue(pub Vec<Download>);

impl Queue {
    pub fn find(&self, id: &str) -> Option<&Download> {
        self.0.iter().find(|d| d.book.id == id)
    }
    pub fn pending(&self) -> bool {
        self.0.iter().any(Download::pending)
    }

    pub fn button(&self) -> Item {
        let pending = self.0.iter().filter(|d| d.pending()).count();
        let failed = self
            .0
            .iter()
            .filter(|d| matches!(d.state, State::Failed(_)))
            .count();
        let detail = if failed > 0 {
            format!("{pending} pending · {failed} failed")
        } else if pending > 0 {
            format!("{pending} pending")
        } else if self.0.is_empty() {
            "Empty".into()
        } else {
            format!("{} downloaded", self.0.len())
        };
        row("Download Queue", "abs_queue", detail).with_kind(RowKind::Chevron)
    }

    pub(super) fn detail(&self, book: &Book, saved: bool) -> Item {
        let current = self.find(&book.id);
        let (title, note) = match current.map(|d| &d.state) {
            Some(State::Saved) => ("Downloaded", "Available after rescan".into()),
            Some(State::Waiting) => ("Queued", "Waiting to download".into()),
            Some(State::Active { total: 0, .. }) => ("Downloading…", "Starting…".into()),
            Some(State::Active { bytes, total, .. }) => (
                "Downloading…",
                format!("{}%", bytes.saturating_mul(100) / total),
            ),
            _ if saved => ("Downloaded", "Available in Audiobooks".into()),
            Some(State::Failed(reason)) => ("Retry Download", reason.clone()),
            None => ("Add to Queue", "Download in the background".into()),
        };
        let mut action = row(title, "abs_download", note);
        action.enabled = !saved && current.is_none_or(|d| matches!(d.state, State::Failed(_)));
        action
    }

    pub(crate) fn page(&self) -> Page {
        if self.0.is_empty() {
            return Page::hero("No downloads", "Open a book and choose Add to Queue.");
        }
        Page::rows(
            self.0
                .iter()
                .enumerate()
                .map(|(i, job)| {
                    let detail = match job.state {
                        State::Waiting => "Queued · Remove".into(),
                        State::Failed(_) => "Failed · Retry".into(),
                        _ => job.label(),
                    };
                    let mut item = row(&job.book.title, &format!("abs_job:{i}"), detail);
                    item.remote_art = job.cover;
                    item
                })
                .collect(),
        )
    }

    pub fn enqueue(&mut self, book: Book, cover: Option<u64>) -> bool {
        if let Some(index) = self.0.iter().position(|d| d.book.id == book.id) {
            if !matches!(self.0[index].state, State::Failed(_)) {
                return false;
            }
            self.0.remove(index);
        }
        self.0.push(Download {
            book,
            cover,
            state: State::Waiting,
        });
        true
    }

    pub(super) fn select(&mut self, index: usize) {
        let Some(job) = self.0.get(index) else { return };
        match job.state {
            State::Waiting => {
                self.0.remove(index);
            }
            State::Failed(_) => {
                self.enqueue(job.book.clone(), job.cover);
            }
            _ => {}
        }
    }
}

impl Ui {
    pub fn open_downloads(&mut self, m: &mut AppModel) {
        if self.audiobookshelf.queue.is_some() {
            Self::go(m, Screen::Audiobookshelf, FILTER);
        }
    }
}
