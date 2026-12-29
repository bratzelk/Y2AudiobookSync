//! Only dispatch the head of the waiting list. Recheck USB and the mount at
//! dispatch, even if this book was selected much earlier.
use crate::ui::App;
use reborn_core::platform::UsbTransfer;
use reborn_platform::audiobookshelf::worker::{Command, Event};
use reborn_platform::{client, storage};
use reborn_ui::audiobookshelf_ui::queue::{Queue, State};

fn command(request: u64, item: String) -> Result<Command, String> {
    if matches!(
        client::usb_now(),
        UsbTransfer::Ready | UsbTransfer::Starting | UsbTransfer::Copying
    ) {
        return Err("Disconnect USB transfer first".into());
    }
    let root = storage::internal_music_directory();
    let mount_id = storage::sources(&root)
        .into_iter()
        .find(|s| s.online && s.root == root)
        .and_then(|s| s.mount_id)
        .ok_or("Internal storage unavailable")?;
    Ok(Command::Download {
        request,
        root,
        mount_id,
        item,
    })
}

impl App {
    pub fn pending(&self) -> bool {
        self.ui
            .audiobookshelf
            .queue
            .as_ref()
            .is_some_and(Queue::pending)
    }

    fn next(&mut self) -> Option<(u64, String)> {
        let view = &mut self.ui.audiobookshelf;
        let jobs = &mut view.queue.as_mut()?.0;
        if jobs.iter().any(|d| matches!(d.state, State::Active { .. })) {
            return None;
        }
        let job = jobs
            .iter_mut()
            .find(|d| matches!(d.state, State::Waiting))?;
        view.sequence = view.sequence.wrapping_add(1);
        let request = view.sequence;
        job.state = State::Active {
            request,
            bytes: 0,
            total: 0,
        };
        Some((request, job.book.id.clone()))
    }

    pub fn start_next(&mut self, submit: impl FnOnce(Command) -> Result<(), &'static str>) -> bool {
        self.dispatch(|request, item| submit(command(request, item)?).map_err(str::to_owned))
    }

    pub(super) fn dispatch(
        &mut self,
        start: impl FnOnce(u64, String) -> Result<(), String>,
    ) -> bool {
        let Some((request, item)) = self.next() else {
            return false;
        };
        if let Err(error) = start(request, item) {
            self.transfer_event(Event::Download {
                request,
                result: Err(error),
            });
        }
        true
    }

    // Transfer replies never complete a pending browse or cover request.
    pub fn transfer_event(&mut self, event: Event) -> bool {
        let request = match &event {
            Event::Progress { request, .. } | Event::Download { request, .. } => *request,
            _ => return false,
        };
        let view = &mut self.ui.audiobookshelf;
        let Some(job) = view.queue.as_mut().and_then(|q| {
            q.0.iter_mut()
                .find(|d| matches!(d.state,State::Active{request:id,..} if id==request))
        }) else {
            return false;
        };
        if !view.connected && matches!(event, Event::Download { .. }) {
            *self = Self::new();
            self.fail("Sign in to Audiobookshelf again".into());
            return true;
        }
        match event {
            Event::Progress { bytes, total, .. } => {
                job.state = State::Active {
                    request,
                    bytes,
                    total,
                };
            }
            Event::Download { result: Ok(()), .. } => {
                job.state = State::Saved;
                if view.selected.as_ref().is_some_and(|b| b.id == job.book.id) {
                    view.downloaded = Some(true);
                }
                let title = job.book.title.clone();
                self.ui.flash(format!("Downloaded · {title}"));
            }
            Event::Download {
                result: Err(error), ..
            } => {
                if matches!(
                    error.as_str(),
                    "Sign in to Audiobookshelf again" | "Sign in to Audiobookshelf"
                ) {
                    job.state = State::Failed(error.clone());
                    self.fail(error);
                } else {
                    let title = job.book.title.clone();
                    job.state = State::Failed(error);
                    self.ui.flash(format!("Download failed · {title}"));
                }
            }
            _ => return false,
        }
        true
    }
}
