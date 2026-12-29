use super::*;
use reborn_core::{AudiobookshelfRequest as Request, Screen};
use reborn_graphics::Tex;
use reborn_platform::audiobookshelf::{BookPage, Library};
use reborn_ui::keyboard::Purpose;

fn home(connected: bool) -> App {
    let mut app = App::new();
    app.ui.ui_motion = false;
    app.receive(Event::Status {
        request: 1,
        connected,
        username: None,
    })
    .unwrap();
    app
}

fn preview(app: &App, name: &str) {
    let frame = app.ui.draw(&app.model, &[], false);
    assert!(!frame.is_empty());
    if let Some(dir) = std::env::var_os("ABS_PREVIEW_DIR") {
        std::fs::write(
            PathBuf::from(dir).join(format!("{name}.json")),
            serde_json::to_vec(&frame).unwrap(),
        )
        .unwrap();
    }
}

#[test]
fn sign_in_uses_the_reborn_keyboard_and_keeps_password_spaces() {
    let mut app = home(false);
    app.action(Action::NavigateDown);
    app.action(Action::Select);
    assert_eq!(
        app.ui.keyboard.as_ref().unwrap().purpose,
        Purpose::AbsServer
    );
    app.action(Action::NavigateRight);
    app.action(Action::Select);
    let kb = app.ui.keyboard.as_mut().unwrap();
    assert_eq!(kb.text.chars().count(), 1);
    kb.text = "https://books.example.org".into();
    preview(&app, "keyboard");
    app.action(Action::ContextMenu);
    let kb = app.ui.keyboard.as_mut().unwrap();
    assert!(matches!(kb.purpose, Purpose::AbsUsername { .. }));
    kb.text = "reader".into();
    app.action(Action::ContextMenu);
    let kb = app.ui.keyboard.as_mut().unwrap();
    assert!(matches!(kb.purpose, Purpose::AbsPassword { .. }));
    assert!(!kb.reveal);
    kb.text = " secret ".into();
    assert!(
        matches!(app.action(Action::ContextMenu),Some(Request::SignIn{password,..}) if password==" secret ")
    );
}

fn books() -> App {
    let mut app = home(true);
    assert!(matches!(
        app.action(Action::Select),
        Some(Request::Libraries)
    ));
    app.receive(Event::Libraries {
        request: 2,
        result: Ok(vec![Library {
            id: "fiction".into(),
            name: "Fiction".into(),
            media_type: "book".into(),
        }]),
    })
    .unwrap();
    assert!(matches!(
        app.action(Action::Select),
        Some(Request::Books { page: 0, .. })
    ));
    let titles = [
        "The Harbour at Dawn",
        "North of Summer",
        "The Last Observers",
        "Field Notes",
        "An Island Winter",
    ];
    let results = titles
        .into_iter()
        .enumerate()
        .map(|(i, title)| {
            serde_json::from_value(serde_json::json!({
                "id":i.to_string(),
                "media":{"metadata":{"title":title,"authorName":"Alex Morgan"}}
            }))
            .unwrap()
        })
        .collect();
    app.receive(Event::Books {
        request: 3,
        result: Ok(BookPage {
            results,
            total: 5,
            page: 0,
        }),
    })
    .unwrap();
    app
}

#[test]
fn list_and_details_share_the_selected_cover() {
    let mut app = books();
    assert_eq!(app.next_cover().as_deref(), Some("0"));
    load_covers(&mut app);
    app.action(Action::NavigateDown);
    preview(&app, "books");
    assert!(app
        .ui
        .draw(&app.model, &[], false)
        .iter()
        .any(|q| q.tex == Tex::Thumb(256)));
    let req = app.action(Action::Select).unwrap();
    assert!(
        matches!(app.command(req).unwrap(),reborn_platform::audiobookshelf::worker::Command::Downloaded{item,..} if item=="0")
    );
    app.receive(Event::Downloaded {
        request: 4,
        result: Ok(false),
    })
    .unwrap();
    assert_eq!(app.model.screen, Screen::AudiobookshelfBook);
    preview(&app, "detail");
    assert!(app
        .ui
        .draw(&app.model, &[], false)
        .iter()
        .any(|q| q.tex == Tex::Thumb(256)));
    app.action(Action::Select);
    assert!(app.pending());
    assert_eq!(app.model.screen, Screen::AudiobookshelfBooks);
}

#[test]
fn search_and_cancel_stay_in_the_library() {
    let mut app = books();
    app.action(Action::Select);
    assert_eq!(
        app.ui.keyboard.as_ref().unwrap().purpose,
        Purpose::AbsSearch
    );
    app.action(Action::Home);
    assert!(app.ui.keyboard.is_none());
    assert_eq!(app.model.screen, Screen::AudiobookshelfBooks);
    app.action(Action::Select);
    app.ui.keyboard.as_mut().unwrap().text = "Harbour".into();
    assert!(
        matches!(app.action(Action::ContextMenu),Some(Request::Search{library,query}) if library=="fiction" && query=="Harbour")
    );
}

fn load_covers(app: &mut App) {
    for i in 0..5 {
        app.ui.audiobookshelf.cover_requested.insert(i.to_string());
        app.attach(i.to_string(), (i + 1) << 8);
    }
    app.ui.set_resident_thumbs((1..=5).map(|i| i << 8));
}

fn add_next(app: &mut App) {
    app.action(Action::NavigateDown);
    let req = app.action(Action::Select).unwrap();
    app.command(req).unwrap();
    app.receive(Event::Downloaded {
        request: 4,
        result: Ok(false),
    })
    .unwrap();
    app.action(Action::Select);
    assert_eq!(app.model.screen, Screen::AudiobookshelfBooks);
}

fn start(app: &mut App, expected: &str) -> u64 {
    let mut id = 0;
    assert!(app.dispatch(|request, item| {
        assert_eq!(item, expected);
        id = request;
        Ok(())
    }));
    id
}

#[test]
fn queue_in_order_while_browsing_then_exit_once() {
    let mut app = books();
    add_next(&mut app);
    let first = start(&mut app, "0");
    assert!(app.next_cover().is_some());
    load_covers(&mut app);
    app.transfer_event(Event::Progress {
        request: first,
        bytes: 42,
        total: 100,
    });
    add_next(&mut app);
    add_next(&mut app);
    assert!(!app.dispatch(|_, _| panic!("second download started early")));
    app.ui.notice.clear();
    preview(&app, "pending");
    app.action(Action::ContextMenu);
    assert_eq!(app.model.navigation.filter, "abs_downloads");
    preview(&app, "queue");
    app.action(Action::Back);
    assert_eq!(app.model.screen, Screen::AudiobookshelfBooks);
    app.action(Action::NavigateDown);
    let req = app.action(Action::Select).unwrap();
    app.command(req).unwrap();
    app.transfer_event(Event::Download {
        request: first,
        result: Ok(()),
    });
    assert!(app.ui.audiobookshelf.loading);
    assert_eq!(app.ui.audiobookshelf.downloaded, None);
    app.receive(Event::Downloaded {
        request: 6,
        result: Ok(false),
    })
    .unwrap();
    let second = start(&mut app, "1");
    assert!(!app.transfer_event(Event::Progress {
        request: first,
        bytes: 1,
        total: 1
    }));
    app.transfer_event(Event::Download {
        request: second,
        result: Ok(()),
    });
    assert_eq!(app.ui.audiobookshelf.downloaded, Some(false));
    for _ in 0..3 {
        app.action(Action::Back);
    }
    assert_eq!(app.model.screen, Screen::Audiobookshelf);
    app.action(Action::Back);
    assert!(!app.exit);
    assert_eq!(app.model.navigation.filter, "abs_downloads");
    let third = start(&mut app, "2");
    app.transfer_event(Event::Download {
        request: third,
        result: Ok(()),
    });
    assert!(!app.busy());
    app.action(Action::Back);
    app.action(Action::Back);
    assert!(app.exit);
}

#[test]
fn duplicate_removal_failure_and_retry() {
    let mut app = books();
    add_next(&mut app);
    let first = start(&mut app, "0");
    add_next(&mut app);
    add_next(&mut app);
    let q = app.ui.audiobookshelf.queue.as_mut().unwrap();
    assert!(!q.enqueue(q.0[0].book.clone(), None));
    assert!(!q.enqueue(q.0[1].book.clone(), None));
    app.action(Action::ContextMenu);
    app.action(Action::NavigateDown);
    app.action(Action::Select);
    assert!(app
        .ui
        .audiobookshelf
        .queue
        .as_ref()
        .unwrap()
        .find("1")
        .is_none());
    app.transfer_event(Event::Download {
        request: first,
        result: Err("Connection lost".into()),
    });
    let third = start(&mut app, "2");
    app.action(Action::NavigateUp);
    app.action(Action::Select);
    app.transfer_event(Event::Download {
        request: third,
        result: Ok(()),
    });
    let retry = start(&mut app, "0");
    assert_ne!(first, retry);
    app.transfer_event(Event::Download {
        request: retry,
        result: Ok(()),
    });
    assert!(!app.pending());
}

#[test]
fn failed_dispatch_does_not_block_other_books_or_sign_out_early() {
    let mut app = books();
    add_next(&mut app);
    add_next(&mut app);
    assert!(app.dispatch(|_, _| Err("Storage unavailable".into())));
    let id = start(&mut app, "1");
    app.fail("Sign in to Audiobookshelf again".into());
    assert!(app.busy());
    assert!(app.action(Action::Select).is_none());
    app.transfer_event(Event::Download {
        request: id,
        result: Err("Sign in to Audiobookshelf".into()),
    });
    assert!(!app.busy());
    assert!(!app.ui.audiobookshelf.connected);
    assert!(!app.exit);
}

#[test]
fn session_reports_ready_sleep_and_wake() {
    use std::io::{BufRead, BufReader, Write};
    let (mut host, client) = UnixStream::pair().unwrap();
    host.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let mut session = Session::open(client).unwrap();
    session.ready().unwrap();
    session.keep_awake(true).unwrap();
    session.keep_awake(true).unwrap();
    host.write_all(b"{\"event\":\"screen_off\"}\n{\"event\":\"screen_on\"}\n")
        .unwrap();
    for off in [true, false] {
        let until = Instant::now() + Duration::from_secs(2);
        loop {
            if let Some(actual) = session.poll().unwrap() {
                assert_eq!(actual, off);
                break;
            }
            assert!(Instant::now() < until);
            std::thread::yield_now();
        }
        if off {
            session.released().unwrap();
        }
    }
    session.keep_awake(false).unwrap();
    let lines = BufReader::new(host)
        .lines()
        .take(4)
        .map(Result::unwrap)
        .collect::<Vec<_>>();
    assert_eq!(
        lines,
        [
            r#"{"op":"ready"}"#,
            r#"{"op":"keep_awake","on":true}"#,
            r#"{"op":"screen_is_off"}"#,
            r#"{"op":"keep_awake","on":false}"#
        ]
    );
}

#[test]
fn physical_buttons_type_and_submit_in_keyboard_mode() {
    use reborn_core::{
        NormalizedInput::{LongPress, Press, Release},
        PhysicalControl::{Next, Select},
    };
    use reborn_platform::input::InputEvent;
    let mut app = home(false);
    app.action(Action::NavigateDown);
    let mut router = ActionRouter::new();
    for input in [
        Press(Select),
        Release(Select),
        Press(Next),
        Release(Next),
        Press(Select),
        Release(Select),
        Press(Select),
        LongPress(Select),
        Release(Select),
    ] {
        router.set_context(app.ui.button_context(&app.model));
        let event = InputEvent {
            device: "buttons".into(),
            input,
            kernel_mono_us: None,
        };
        for action in router.route(&event, true) {
            app.action(action);
        }
    }
    assert!(
        matches!(&app.ui.keyboard.unwrap().purpose,Purpose::AbsUsername{server} if server=="w")
    );
}

#[test]
fn phone_setup_cancels_and_manual_key_is_masked() {
    let mut app = home(false);
    preview(&app, "sign-in");
    app.action(Action::Select);
    assert!(app.busy());
    app.ui.audiobookshelf.phone = Some(Box::new(reborn_ui::audiobookshelf_ui::Phone {
        url: "https://192.168.100.200:45678".into(),
        pin: "012345".into(),
        fingerprint: "0123456789ABCDEF".repeat(4),
    }));
    preview(&app, "phone");
    app.action(Action::Back);
    assert!(!app.busy() && !app.exit && app.ui.audiobookshelf.phone.is_none());
    app.action(Action::NavigateDown);
    app.action(Action::NavigateDown);
    app.action(Action::Select);
    app.ui.keyboard.as_mut().unwrap().text = "https://books.test".into();
    app.action(Action::ContextMenu);
    let kb = app.ui.keyboard.as_mut().unwrap();
    assert!(matches!(kb.purpose, Purpose::AbsKey { .. }));
    kb.text = "private-key".into();
    assert!(!kb.reveal && !format!("{kb:?}").contains("private-key"));
    assert!(
        matches!(app.action(Action::ContextMenu),Some(Request::ApiKey{key,..}) if key=="private-key")
    );
}
