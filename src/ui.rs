use reborn_platform::{
    audiobookshelf::{
        worker::{Command, Event},
        Book,
    },
    storage,
};
use std::path::Path;

pub fn supported(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()),
        Some(
            "flac"
                | "mp3"
                | "aac"
                | "m4a"
                | "m4b"
                | "ogg"
                | "oga"
                | "opus"
                | "wav"
                | "aiff"
                | "aif"
                | "aifc"
                | "ape"
                | "wv"
        )
    )
}

use reborn_core::{Action, AppModel, AudiobookshelfRequest as Request, Effect, Screen};
use reborn_ui::{audiobookshelf_ui as abs, Ui};

use reborn_platform::audiobookshelf::pairing::{Pairing, Update};

pub struct App {
    pairing: Option<Box<Pairing>>,
    pub ui: Ui,
    pub model: AppModel,
    pub exit: bool,
}

fn book(value: Book) -> abs::Book {
    abs::Book {
        id: value.id,
        title: value.media.metadata.title,
        author: value.media.metadata.author_name.unwrap_or_default(),
    }
}

fn initial_ui() -> Ui {
    let mut ui = Ui::default();
    ui.audiobookshelf.loading = true;
    ui.audiobookshelf.queue = Some(abs::queue::Queue::default());
    ui
}

fn initial_model() -> AppModel {
    AppModel {
        screen: Screen::Audiobookshelf,
        ..Default::default()
    }
}

impl App {
    pub fn new() -> Self {
        Self {
            ui: initial_ui(),
            pairing: None,
            model: initial_model(),
            exit: false,
        }
    }

    pub fn busy(&self) -> bool {
        let view = &self.ui.audiobookshelf;
        view.loading || view.pairing || self.pending()
    }

    fn stop_setup(&mut self) {
        self.pairing = None;
        self.ui.audiobookshelf.pairing = false;
        self.ui.audiobookshelf.phone = None;
    }

    pub fn poll_setup(&mut self) -> Option<Update> {
        if !self.ui.audiobookshelf.pairing {
            return None;
        }
        if self.model.screen_off {
            self.stop_setup();
            return None;
        }
        if self.pairing.is_none() {
            let Ok(pairing) = Pairing::start() else {
                self.stop_setup();
                return Some(Update::Failed("Could not start phone setup"));
            };
            self.pairing = Some(Box::new(pairing));
        }
        let update = self.pairing.as_ref()?.poll()?;
        if !matches!(update, Update::Ready { .. }) {
            self.stop_setup();
        }
        Some(update)
    }

    pub fn action(&mut self, action: Action) -> Option<Request> {
        if self.ui.audiobookshelf.pairing {
            if matches!(action, Action::Back | Action::Select) {
                self.stop_setup();
            }
            return None;
        }
        if self.ui.audiobookshelf.loading {
            return None;
        }
        if self.ui.keyboard.is_none() {
            if action == Action::ContextMenu
                && self.ui.audiobookshelf.connected
                && self.ui.audiobookshelf.error.is_none()
            {
                self.ui.open_downloads(&mut self.model);
                return None;
            }
            if !matches!(
                action,
                Action::Back
                    | Action::Select
                    | Action::NavigateUp
                    | Action::NavigateDown
                    | Action::WheelClockwise(_)
                    | Action::WheelCounterClockwise(_)
            ) {
                return None;
            }
            if matches!(action, Action::Back | Action::Select)
                && self.ui.audiobookshelf.error.take().is_some()
            {
                if self.model.screen != Screen::Audiobookshelf {
                    self.ui.model_action(&mut self.model, Action::Back);
                }
                return None;
            }
            if action == Action::Back
                && self.model.screen == Screen::Audiobookshelf
                && self.model.navigation.filter.is_empty()
            {
                if self.pending() {
                    self.ui.open_downloads(&mut self.model);
                    self.ui.flash("Downloads in progress");
                    return None;
                }
                self.exit = true;
                return None;
            }
        }
        match self.ui.model_action(&mut self.model, action) {
            Effect::Audiobookshelf(request) => Some(request),
            _ => None,
        }
    }

    pub fn command(&mut self, req: Request) -> Result<Command, String> {
        let view = &mut self.ui.audiobookshelf;
        view.sequence = view.sequence.wrapping_add(1);
        let request = view.sequence;
        Ok(match req {
            Request::Status => Command::Status { request },
            Request::SignIn {
                server,
                username,
                password,
            } => Command::SignIn {
                request,
                server,
                username,
                password,
            },
            Request::ApiKey { server, key } => Command::ApiKey {
                request,
                server,
                key,
            },
            Request::Libraries => Command::Libraries { request },
            Request::Books { library, page } => Command::Books {
                request,
                library,
                page,
            },
            Request::Search { library, query } => Command::Search {
                request,
                library,
                query,
            },
            Request::Forget => Command::Forget { request },
            Request::OpenBook { item } => {
                view.loading = true;
                view.cover_key = view.cover_keys.get(&item).copied();
                Command::Downloaded {
                    request,
                    item,
                    root: storage::internal_music_directory(),
                }
            }
            Request::Download { .. } => return Err("Use the download queue".into()),
        })
    }

    pub fn fail(&mut self, error: String) {
        if matches!(
            error.as_str(),
            "Sign in to Audiobookshelf again" | "Sign in to Audiobookshelf"
        ) {
            // Never sign in to another server while an old transfer could retry.
            if let Some(queue) = &mut self.ui.audiobookshelf.queue {
                queue
                    .0
                    .retain(|job| matches!(job.state, abs::queue::State::Active { .. }));
            }
            if self.pending() {
                self.ui.audiobookshelf.connected = false;
                self.ui.audiobookshelf.loading = true;
                self.ui
                    .flash("Session expired · Finishing current transfer");
                return;
            }
            *self = Self::new();
        }
        let view = &mut self.ui.audiobookshelf;
        view.loading = false;
        view.progress = None;
        view.error = Some(error);
    }

    // Foreground requests run one at a time. Cover replies are handled independently.
    pub fn receive(&mut self, event: Event) -> Result<(), String> {
        let view = &mut self.ui.audiobookshelf;
        view.loading = false;
        match event {
            Event::Status {
                connected,
                username,
                ..
            } => {
                view.connected = connected;
                view.username = username;
            }
            Event::SignIn {
                result, username, ..
            } => {
                result?;
                self.model.navigation.focus = 0;
                view.connected = true;
                view.username = username;
            }
            Event::Forget { result, .. } => {
                let revoked = result?;
                *view = abs::View {
                    queue: Some(abs::queue::Queue::default()),
                    ..Default::default()
                };
                if !revoked {
                    self.ui.flash("Signed out here; server session may remain");
                }
            }
            Event::Libraries { result, .. } => {
                view.libraries = result?
                    .into_iter()
                    .filter(|l| l.media_type == "book")
                    .map(|l| abs::Library {
                        id: l.id,
                        name: l.name,
                    })
                    .collect();
            }
            Event::Books { result, .. } => {
                let page = result?;
                view.total = page.total;
                view.searching = false;
                self.set_books(page.results.into_iter().map(book).collect());
            }
            Event::Search { result, .. } => {
                view.searching = true;
                self.set_books(
                    result?
                        .book
                        .into_iter()
                        .map(|b| book(b.library_item))
                        .collect(),
                );
            }
            Event::Downloaded { result, .. } => view.downloaded = Some(result?),
            _ => return Err("Unexpected Audiobookshelf response".into()),
        }
        Ok(())
    }

    fn set_books(&mut self, books: Vec<abs::Book>) {
        let view = &mut self.ui.audiobookshelf;
        view.books = books;
        view.selected = None;
        view.cover_keys.clear();
        view.cover_requested.clear();
        view.cover_key = None;
        self.model.navigation.focus = 0;
        self.model.navigation.scroll = 0;
    }

    pub fn next_cover(&self) -> Option<String> {
        let view = &self.ui.audiobookshelf;
        if view.loading || view.error.is_some() || self.ui.keyboard.is_some() {
            return None;
        }
        let missing = |book: &&abs::Book| !view.cover_requested.contains(&book.id);
        let book = match self.model.screen {
            Screen::AudiobookshelfBook => view.selected.as_ref().filter(missing),
            Screen::AudiobookshelfBooks => {
                let start = self
                    .model
                    .navigation
                    .scroll
                    .saturating_sub(1 + usize::from(view.searching));
                view.books.iter().skip(start).take(10).find(missing)
            }
            _ => None,
        };
        book.map(|b| b.id.clone())
    }

    pub fn attach(&mut self, item: String, key: u64) {
        let view = &mut self.ui.audiobookshelf;
        if view.selected.as_ref().is_some_and(|b| b.id == item) {
            view.cover_key = Some(key);
        }
        if let Some(queue) = &mut view.queue {
            if let Some(job) = queue.0.iter_mut().find(|d| d.book.id == item) {
                job.cover = Some(key);
            }
        }
        view.cover_keys.insert(item, key);
    }
}
