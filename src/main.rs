//! The Reborn Audiobookshelf screens running as a `Y2Linux` program.
#![forbid(unsafe_code)]
mod covers;
mod downloads;
mod session;
mod ui;

use covers::Covers;
use reborn_core::{Action, AudiobookshelfRequest};
use reborn_graphics::Renderer;
use reborn_observability::Observer;
use reborn_platform::{
    audiobookshelf::worker::{Event, Worker},
    input::{ActionRouter, InputManager},
};
use session::Session;
use std::{
    os::unix::net::UnixStream,
    path::PathBuf,
    time::{Duration, Instant},
};
use ui::App;

fn send(app: &mut App, worker: &Worker, request: AudiobookshelfRequest) {
    if let Err(error) = app
        .command(request)
        .and_then(|cmd| worker.submit(cmd).map_err(str::to_owned))
    {
        app.fail(error);
    }
}

fn process_input(
    app: &mut App,
    worker: &Worker,
    inputs: &mut InputManager,
    router: &mut ActionRouter,
) -> bool {
    let mut dirty = false;
    router.begin_batch();
    for event in inputs.poll() {
        if app.model.screen_off {
            continue;
        }
        router.set_context(app.ui.button_context(&app.model));
        for action in router.route(&event, true) {
            if !matches!(
                action,
                Action::NavigateUp
                    | Action::NavigateDown
                    | Action::NavigateLeft
                    | Action::NavigateRight
                    | Action::Select
                    | Action::Back
                    | Action::Home
                    | Action::ContextMenu
                    | Action::WheelClockwise(_)
                    | Action::WheelCounterClockwise(_)
            ) {
                continue;
            }
            if let Some(request) = app.action(action) {
                send(app, worker, request);
            }
            dirty = true;
        }
    }
    dirty
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut stage = "initialization";
    let result = run(&mut stage);
    if result.is_err() {
        report_failure(stage);
    }
    result
}

fn report_failure(stage: &str) {
    use std::io::Write;
    let path = format!(
        "/media/internal/music/Audiobookshelf-error-{}.txt",
        std::process::id()
    );
    if let Ok(mut file) = std::fs::File::create_new(path) {
        drop(writeln!(
            file,
            "Audiobookshelf {} failed during {stage}",
            env!("CARGO_PKG_VERSION")
        ));
    }
}

fn process_setup(app: &mut App, worker: &Worker) -> bool {
    if let Some(update) = app.poll_setup() {
        use reborn_platform::audiobookshelf::pairing::Update;

        match update {
            Update::Ready {
                url,
                pin,
                fingerprint,
            } => {
                app.ui.audiobookshelf.phone = Some(Box::new(reborn_ui::audiobookshelf_ui::Phone {
                    url,
                    pin,
                    fingerprint,
                }));
            }
            Update::Submit(request) => {
                app.ui.audiobookshelf.loading = true;
                send(app, worker, request);
            }
            Update::Failed(message) => app.fail(message.into()),
        }
        true
    } else {
        false
    }
}
fn run(stage: &mut &'static str) -> Result<(), Box<dyn std::error::Error>> {
    reborn_platform::install_signals();
    let data =
        PathBuf::from(std::env::var_os("Y2_PROGRAM_DATA").ok_or("Missing app data directory")?);
    let socket = std::env::var_os("Y2_SESSION_SOCKET").ok_or("Missing session socket")?;
    *stage = "session connection";
    let mut session = Session::open(UnixStream::connect(socket)?)?;
    *stage = "logging";
    let log = Observer::new(&data.join("logs"))?;
    *stage = "display initialization";
    let mut renderer = Renderer::open(&reborn_ui::atlases(), log)?;
    let mut inputs = InputManager::open();
    let mut router = ActionRouter::new();
    let mut covers = Covers::default();
    *stage = "worker startup";
    let (worker, downloads) = Worker::start_pair(data.join("account.json"), ui::supported)?;
    let mut app = App::new();
    send(&mut app, &worker, AudiobookshelfRequest::Status);
    let mut refresh_status = Instant::now();
    let mut first = true;
    let mut dirty = true;
    *stage = "first frame";
    while !reborn_platform::stop_requested() && !app.exit {
        while let Some(off) = session.poll()? {
            renderer.sleep(off)?;
            app.model.screen_off = off;
            inputs.reset();
            router.reset();
            if off {
                session.released()?;
            }
            dirty = true;
        }
        dirty |= process_input(&mut app, &worker, &mut inputs, &mut router);
        dirty |= process_setup(&mut app, &worker);
        while let Some(event) = worker.poll()? {
            if let Event::ListCover { item, result, .. } = event {
                covers.received(item, result);
            } else {
                if let Err(error) = app.receive(event) {
                    app.fail(error);
                }
                dirty = true;
            }
        }
        while let Some(event) = downloads.poll()? {
            dirty |= app.transfer_event(event);
        }
        dirty |= app.start_next(|command| downloads.submit(command));
        session.keep_awake(app.busy())?;
        let mut wait = 100;
        if !app.model.screen_off {
            if Instant::now() >= refresh_status {
                use reborn_platform::power;
                app.model.platform.battery = power::battery(&power::status());
                app.ui.ui_motion = !app.model.battery_saver_active();
                refresh_status = Instant::now() + Duration::from_secs(10);
                dirty = true;
            }
            dirty |= covers.tick(&mut app, &worker, &mut renderer);
            dirty |= app.ui.expire_notice();
            if dirty || app.ui.animating() {
                app.ui.normalize(&mut app.model, &[]);
                renderer.render(&app.ui.draw(&app.model, &[], false))?;
                if first {
                    *stage = "session ready";
                    session.ready()?;
                    *stage = "event loop";
                    first = false;
                }
                dirty = false;
            }
            if app.ui.animating() {
                wait = 16;
            }
        }
        inputs.wait(Duration::from_millis(wait))?;
    }
    session.keep_awake(false)?;
    Ok(())
}

#[cfg(test)]
mod tests;
