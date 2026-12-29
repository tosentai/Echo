use super::*;
use clipboard_formats::*;
use serde_json::json;
use storage::Store;
#[test]
fn privacy_rules() {
    for s in [
        "sk-1234567890abcdef",
        "-----BEGIN RSA PRIVATE KEY-----",
        "api_key = abcdefghijk",
        "eyJabcdef.abcdefgh.abcdefgh",
        "Bearer abcdef123456",
    ] {
        assert!(privacy::sensitive(s))
    }
    assert!(!privacy::sensitive("Вітаю!"));
    assert!(privacy::excluded("KeePassXC.exe", ""));
    assert!(privacy::excluded("Code.exe", "chrome, code"));
}
#[test]
fn classifiers() {
    for (s, t) in [
        ("Тест", "text"),
        ("a@example.org", "contact"),
        ("+380 98 123 45 67", "contact"),
        ("https://example.org/", "link"),
        ("fn main() {}", "code"),
        ("#abcd12", "color"),
        ("hsl(12, 12%, 50%)", "color"),
        (r"C:\Temp\file", "file"),
    ] {
        assert_eq!(classify(s), t)
    }
}
#[test]
fn hotkey_filter() {
    use shortcuts::{filter, parse};
    assert!(parse("Ctrl+V").is_none());
    assert!(parse("Ctrl+Shift+V").is_some());
    assert!(parse("X").is_none());
    assert_eq!(filter(false, false, true, false), (true, true, true));
    assert_eq!(filter(true, false, true, false), (true, true, false));
    assert_eq!(filter(true, true, false, false), (false, true, false));
    assert_eq!(filter(false, false, true, true), (false, false, false));
    assert_eq!(filter(false, false, false, false), (false, false, false));
}
#[test]
fn database() {
    let file = std::env::temp_dir().join(format!("echo-test-{}.db", now()));
    let path = file.to_str().unwrap();
    let mut s = Store::open(path).unwrap();
    assert!(s.fts);
    s.configure(json!({}), json!([{"name":"Work","id":"a"}]), json!([]))
        .unwrap();
    let c = Clip {
        text: "Тестове повідомлення https://example.org".into(),
        app: "chrome.exe".into(),
        tags: vec!["Test".into()],
        folders: vec!["a".into()],
        favorite: true,
        ..Default::default()
    };
    s.collect = true;
    for _ in 0..2 {
        s.record(c.clone(), &[]).unwrap();
    }
    assert_eq!(s.items.len(), 1);
    assert_eq!(s.queue.len(), 2);
    s.skip(0);
    assert_eq!(s.done, 1);
    let q = search::Search {
        q: "ПОВІДОМ EXAMP app:chrome type:text tag:test folder:work is:favorite date:today".into(),
        ..Default::default()
    };
    let ids = q.find(&mut s.db, s.fts).unwrap();
    assert_eq!(ids.len(), 1);
    drop(s);
    let bytes = std::fs::read(path).unwrap();
    assert!(!bytes.windows(7).any(|s| s == b"example"));
    let mut s = Store::open(path).unwrap();
    assert_eq!(s.items.len(), 1);
    s.prefs = json!({"limit":0});
    s.prune().unwrap();
    assert_eq!(s.items.len(), 1);
    s.remove(&ids, true).unwrap();
    assert!(s.items.is_empty());
    assert!(q.find(&mut s.db, s.fts).unwrap().is_empty());
    drop(s);
    std::fs::remove_file(path).unwrap()
}
#[test]
fn images() {
    let img = image::DynamicImage::new_rgb8(24, 28);
    let b = serialize_image(&img, image::ImageFormat::Bmp).unwrap();
    let (c, png) = Clip::image(&b[14..], true, 10000).unwrap();
    assert!(!c.thumb.is_empty());
    assert_eq!(c.dimensions, "24 × 28");
    assert!(Clip::image(&png, false, 3).is_err());
    assert!(Clip::image(&png, false, 10000).is_ok());
}
#[test]
fn speed() {
    let mut s = Store::open(":memory:").unwrap();
    let t = std::time::Instant::now();
    s.db.transaction(|db| {
        for i in 0..10000 {
            let c = Clip {
                id: i.to_string(),
                time: i,
                text: format!("Мій проєкт {i} — clipboard example for search"),
                kind: "text".into(),
                ..Default::default()
            };
            storage::index(db, &c, true, &json!([]))?;
        }
        Ok(())
    })
    .unwrap();
    println!("Build 10000 FTS rows {:?}", t.elapsed());
    for q in ["проєкт 972", "example", "type:text clipboard 9987"] {
        let query = search::Search {
            q: q.into(),
            ..Default::default()
        };
        let mut times = vec![];
        for _ in 0..40 {
            let t = std::time::Instant::now();
            assert!(!query.find(&mut s.db, true).unwrap().is_empty());
            times.push(t.elapsed())
        }
        times.sort();
        println!("{q} median {:?} p95 {:?}", times[20], times[37]);
    }
}
#[test]
fn native_registration() {
    let (hwnd, rx) = shortcuts::start(json!({"replace":true})).unwrap();
    for mode in [true, false] {
        if !mode {
            shortcuts::update(json!({"replace":false}));
        }
        loop {
            if let shortcuts::Event::Status(status) =
                rx.recv_timeout(std::time::Duration::from_secs(3)).unwrap()
            {
                println!("Registration {status}");
                assert_eq!(status["listen"], true);
                if status["nextHook"] == true {
                    assert!(!status["failed"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|k| k == "next"));
                }
                if !mode {
                    use windows_sys::Win32::UI::{
                        Input::KeyboardAndMouse::{MOD_ALT, MOD_CONTROL},
                        WindowsAndMessaging::{PostMessageW, WM_HOTKEY},
                    };
                    assert_eq!(status["mode"], "off");
                    let mut n = 1;
                    if status["nextHook"] == true {
                        let mods = MOD_CONTROL | MOD_ALT;
                        assert!(!shortcuts::route_v(mods, false));
                        shortcuts::queue_available(true, false);
                        for _ in 0..3 {
                            assert!(shortcuts::route_v(mods, false));
                            assert!(shortcuts::route_v(mods, false)); // physical autorepeat
                            assert!(shortcuts::route_v(mods, true));
                        }
                        n += 3;
                        shortcuts::queue_available(false, false);
                    }
                    // Exercise the registered shortcut path without generating system input.
                    assert_ne!(unsafe { PostMessageW(hwnd as _, WM_HOTKEY, 2, 0) }, 0);
                    let end = std::time::Instant::now() + std::time::Duration::from_secs(2);
                    let mut actions = 0;
                    while actions < n && std::time::Instant::now() < end {
                        if let Ok(shortcuts::Event::Action(i, _)) =
                            rx.recv_timeout(std::time::Duration::from_millis(100))
                        {
                            assert_eq!(i, 2);
                            actions += 1;
                        }
                    }
                    assert_eq!(actions, n);
                    assert!(!rx
                        .try_iter()
                        .any(|e| matches!(e, shortcuts::Event::Action(..))));
                    println!("Windows message loop delivered {actions} queue events");
                    shortcuts::queue_available(true, false);
                    assert!(!shortcuts::route_v(MOD_CONTROL, false));
                    shortcuts::queue_available(true, true);
                    let timeout = std::time::Duration::from_secs(2);
                    assert!(matches!(
                        rx.recv_timeout(timeout).unwrap(),
                        shortcuts::Event::HookChanged
                    ));
                    assert!(shortcuts::ctrl_ready());
                    assert!(!shortcuts::route_v(MOD_CONTROL | 4, false));
                    let mut queue = Store::open(":memory:").unwrap();
                    queue.collect = true;
                    queue.queue = vec!["one".into(), "two".into(), "three".into()];
                    for expected in ["one", "two", "three"] {
                        assert!(shortcuts::route_v(MOD_CONTROL, false));
                        assert!(shortcuts::route_v(MOD_CONTROL, false)); // held V does not repeat
                        assert!(matches!(
                            rx.recv_timeout(timeout).unwrap(),
                            shortcuts::Event::Action(shortcuts::CTRL_QUEUE, _)
                        ));
                        let id = queue.queue[queue.next()].clone();
                        assert_eq!(id, expected);
                        queue.finish_queue_paste(&id, true);
                        shortcuts::queue_available(!queue.queue.is_empty(), queue.ctrl_queue());
                        assert!(shortcuts::route_v(MOD_CONTROL, true));
                    }
                    assert_eq!(queue.done, 3);
                    assert!(!shortcuts::route_v(MOD_CONTROL, false));
                    assert!(!shortcuts::route_v(MOD_CONTROL, true));
                    assert!(!rx
                        .try_iter()
                        .any(|e| matches!(e, shortcuts::Event::Action(..))));
                    println!("Ctrl+V delivered one -> two -> three, then passed through");
                }
                break;
            }
        }
    }
    shortcuts::stop();
}
#[test]
fn ctrl_alt_v_only_matches_an_active_queue() {
    use shortcuts::chord;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
    let combo = MOD_CONTROL | MOD_ALT;
    assert_eq!(chord(combo, false, true, true), Some(2));
    assert_eq!(chord(combo, true, true, true), Some(2));
    assert_eq!(chord(MOD_WIN, true, true, true), Some(0));
    assert_eq!(chord(combo, true, true, false), None);
    assert_eq!(chord(combo, false, false, true), None);
    for mods in [
        0,
        MOD_CONTROL,
        MOD_ALT,
        MOD_SHIFT,
        MOD_WIN,
        combo | MOD_SHIFT,
        combo | MOD_WIN,
    ] {
        assert_eq!(chord(mods, false, true, true), None);
    }
}
#[test]
fn repeated_queue_paste_consumes_only_on_success() {
    let mut s = Store::open(":memory:").unwrap();
    for reverse in [false, true] {
        s.queue = vec!["a".into(), "b".into(), "a".into(), "c".into()];
        s.prefs = json!({"mode":if reverse{"reverse"}else{"sequential"}});
        let mut order = vec![];
        while !s.queue.is_empty() {
            let id = s.queue[s.next()].clone();
            let before = s.queue.clone();
            s.finish_queue_paste(&id, false);
            assert_eq!(s.queue, before);
            s.finish_queue_paste(&id, true);
            assert_eq!(s.queue.len() + 1, before.len());
            order.push(id);
        }
        assert_eq!(
            order,
            if reverse {
                ["c", "a", "b", "a"]
            } else {
                ["a", "b", "a", "c"]
            }
        );
    }
}
#[test]
fn queue_paste_restores_modifiers_and_never_retriggers_itself() {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
    for ctrl in [false, true] {
        for left in [false, true] {
            for right in [false, true] {
                let mut state = [ctrl, left, right];
                let mut count = 0;
                for (key, flags) in windows_integration::paste_keys(ctrl, left, right) {
                    let pressed = flags & KEYEVENTF_KEYUP == 0;
                    match key {
                        VK_CONTROL => state[0] = pressed,
                        VK_LMENU => state[1] = pressed,
                        VK_RMENU => {
                            assert_ne!(flags & KEYEVENTF_EXTENDEDKEY, 0);
                            state[2] = pressed
                        }
                        VK_V => {
                            assert_eq!(state, [true, false, false]);
                            if pressed {
                                count += 1
                            }
                        }
                        _ => panic!("unexpected virtual key"),
                    }
                }
                assert_eq!(count, 1);
                assert_eq!(state, [ctrl, left, right])
            }
        }
    }
}

#[test]
fn ctrl_v_follows_collection_privacy_and_mode() {
    let mut s = Store::open(":memory:").unwrap();
    s.queue = vec!["one".into(), "two".into()];
    assert!(!s.ctrl_queue());
    s.collect = true;
    assert!(s.ctrl_queue());
    s.private = true;
    assert!(!s.ctrl_queue());
    s.private = false;
    s.paused = true;
    assert!(!s.ctrl_queue());
    s.paused = false;
    s.prefs = json!({"mode":"manualMode"});
    assert!(!s.ctrl_queue());
    s.prefs = json!({"mode":"reverse"});
    assert!(s.ctrl_queue());
    assert_eq!(s.next(), 1);
    s.collect = false;
    assert!(!s.ctrl_queue());
    s.collect = true;
    s.queue.clear();
    assert!(!s.ctrl_queue());
}

#[test]
fn startup_defers_all_webviews_until_state_is_registered() {
    let config: Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    let windows = config["app"]["windows"].as_array().unwrap();
    assert!(!windows.is_empty());
    for window in windows {
        assert_eq!(
            window["create"], false,
            "early WebView: {}",
            window["label"]
        );
    }
}
