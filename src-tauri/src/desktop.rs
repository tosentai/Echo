use crate::{shortcuts::Event, storage::flag, *};
use std::sync::atomic::Ordering::SeqCst;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    window::{Effect, EffectsBuilder},
    LogicalSize, PhysicalPosition,
};
use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
pub fn win(app: &AppHandle, label: &str) -> tauri::WebviewWindow {
    app.get_webview_window(label).unwrap()
}
fn place(app: &AppHandle, label: &str, p: &Value) {
    let w = win(app, label);
    let Ok(pt) = w.cursor_position() else { return };
    let Ok(Some(mon)) = w.monitor_from_point(pt.x, pt.y) else {
        return;
    };
    let area = mon.work_area();
    let scale = mon.scale_factor();
    let (width, height): (f64, f64) = if label == "hud" {
        (264., 74.)
    } else if flag(p, "compact", false) {
        (436., 460.)
    } else if p["panelSize"] == "large" {
        (820., 560.)
    } else {
        (680., 480.)
    };
    let width = width.min(area.size.width as f64 / scale);
    let height = height.min(area.size.height as f64 / scale);
    let (left, top) = (area.position.x, area.position.y);
    let right = left + area.size.width as i32 - (width * scale).ceil() as i32;
    let bottom = top + area.size.height as i32 - (height * scale).ceil() as i32;
    let (x, y) = if label == "hud" {
        let side = p["corner"].as_str().unwrap_or("br");
        (
            if side.ends_with('r') {
                right - 20
            } else {
                left + 20
            },
            if side.starts_with('b') {
                bottom - 20
            } else {
                top + 20
            },
        )
    } else if p["center"] == true {
        ((left + right) / 2, (top + bottom) / 2)
    } else {
        (pt.x as i32 + 10, pt.y as i32 + 14)
    };
    let _ = w.set_position(PhysicalPosition::new(
        x.clamp(left, right.max(left)),
        y.clamp(top, bottom.max(top)),
    ));
    let _ = w.set_size(LogicalSize::new(width, height));
}
pub fn changed(app: &AppHandle) {
    let (active, p) = {
        let st = app.state::<State>();
        let s = st.store.lock().unwrap();
        shortcuts::queue_available(!s.queue.is_empty(), s.ctrl_queue());
        (
            s.collect && flag(&s.prefs, "hud", true) && !s.private,
            s.prefs.clone(),
        )
    };
    let w = win(app, "hud");
    if active {
        place(app, "hud", &p);
        let _ = w.show();
    } else {
        let _ = w.hide();
    }
    let _ = app.emit("changed", ());
}
pub fn show(app: &AppHandle, page: &str) {
    let quick = matches!(page, "quick" | "queue");
    let w = win(app, if quick { "quick" } else { "main" });
    if quick {
        let state = app.state::<State>();
        let h = unsafe { GetForegroundWindow() } as usize;
        if w.hwnd().map(|a| a.0 as usize != h).unwrap_or(false) {
            state.target.store(h, SeqCst)
        }
        let p = state.store.lock().unwrap().prefs.clone();
        place(app, "quick", &p);
    } else {
        let _ = w.unminimize();
    }
    let _ = w.show();
    let _ = w.set_focus();
    let _ = w.emit_to(w.label(), "open", page);
}
pub fn notice(app: &AppHandle, msg: &str) {
    let _ = app.emit("notice", msg);
    if msg == "manual" {
        let p = app.state::<State>().store.lock().unwrap().prefs.clone();
        place(app, "hud", &p);
        let _ = win(app, "hud").show();
        let a = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(2800));
            changed(&a);
        });
    }
}
pub fn action(app: &AppHandle, i: usize) -> Result<()> {
    shortcut_action(app, i, unsafe { GetForegroundWindow() } as usize)
}
fn shortcut_action(app: &AppHandle, i: usize, source: usize) -> Result<()> {
    let state = app.state::<State>();
    match i {
        0 => show(app, "quick"),
        4 => show(app, "queue"),
        5 => show(app, "main"),
        8 => show(app, "settings"),
        2 | shortcuts::CTRL_QUEUE => {
            let id = {
                let s = state.store.lock().unwrap();
                // Recheck after dispatch. A previous tap can have consumed the
                // last item before the worker gets to this event.
                if i == shortcuts::CTRL_QUEUE && !s.ctrl_queue() {
                    return Ok(());
                }

                if s.prefs["mode"] == "manualMode" {
                    None
                } else {
                    s.queue.get(s.next()).cloned()
                }
            };
            if let Some(id) = id {
                // Paste back into the originating application when the queue panel has focus.
                let panel = win(app, "quick");
                let target = if panel.hwnd().is_ok_and(|h| h.0 as usize == source) {
                    state.target.load(SeqCst)
                } else {
                    if source == 0 || unsafe { GetForegroundWindow() } as usize != source {
                        return Ok(());
                    }
                    source
                };
                output(app, &state, &id, None, false, true, target, true)?;
            } else {
                show(app, "queue")
            }
        }
        _ => {
            let mut s = state.store.lock().unwrap();
            match i {
                1 => {
                    s.collect = !s.collect;
                    if s.queue.is_empty() {
                        s.done = 0
                    }
                }
                3 => {
                    let n = s.next();
                    s.skip(n)
                }
                6 => {
                    s.paused = !s.paused;
                    let mut p = s.prefs.clone();
                    p["paused"] = json!(s.paused);
                    config(&mut s, p)?;
                }
                7 => s.private = !s.private,
                9 => {
                    let mut p = s.prefs.clone();
                    p["replace"] = json!(!flag(&p, "replace", false));
                    config(&mut s, p.clone())?;
                    shortcuts::update(p);
                }
                _ => {}
            }
            drop(s);
            changed(app)
        }
    }
    Ok(())
}
pub fn handle(app: &AppHandle, e: Event) -> Result<()> {
    let state = app.state::<State>();
    match e {
        Event::Copy => {
            let p = {
                let s = state.store.lock().unwrap();
                if s.private || s.paused || !flag(&s.prefs, "ready", false) || state.qa {
                    return Ok(());
                }
                s.prefs.clone()
            };
            if let Some((c, img)) = clipboard::read(state.hwnd, &p, false)? {
                let mut s = state.store.lock().unwrap();
                if s.private || s.paused || s.prefs != p {
                    return Ok(());
                }
                s.record(c, &img)?;
                drop(s);
                changed(app);
            }
        }
        Event::Action(i, source) => shortcut_action(app, i, source)?,
        Event::HookChanged => {
            let _ = app.emit("changed", ());
        }
        Event::Status(mut v) => {
            v["tray"] = json!(app.tray_by_id("echo").is_some());
            state.store.lock().unwrap().status = v;
            changed(app)
        }
        Event::Refresh => {
            state.store.lock().unwrap().prune()?;
            changed(app)
        }
    }
    Ok(())
}
pub fn menu(app: &AppHandle, en: bool) -> tauri::Result<Menu<tauri::Wry>> {
    let m = Menu::new(app)?;
    for (key, ua, eng) in [
        ("5", "Відкрити Echo", "Open Echo"),
        ("0", "Швидка панель", "Quick panel"),
        ("4", "Черга вставлення", "Paste queue"),
        ("6", "Пауза / Продовжити", "Pause / Resume"),
        ("7", "Інкогніто", "Incognito"),
        ("9", "Замінити Win + V", "Replace Win + V"),
        ("8", "Налаштування", "Settings"),
        ("exit", "Вийти", "Exit"),
    ] {
        m.append(&MenuItem::with_id(
            app,
            key,
            if en { eng } else { ua },
            true,
            None::<&str>,
        )?)?;
    }
    Ok(m)
}
pub fn tray(app: &AppHandle, en: bool) -> tauri::Result<()> {
    TrayIconBuilder::with_id("echo")
        .icon(tauri::image::Image::from_bytes(include_bytes!(
            "../icons/tray.png"
        ))?)
        .tooltip("Echo")
        .menu(&menu(app, en)?)
        .show_menu_on_left_click(false)
        .on_menu_event(|a, e| {
            if e.id.as_ref() == "exit" {
                a.exit(0)
            } else if let Ok(i) = e.id.as_ref().parse() {
                let a = a.clone();
                std::thread::spawn(move || {
                    if let Err(err) = action(&a, i) {
                        notice(&a, &err)
                    }
                });
            }
        })
        .on_tray_icon_event(|t, e| {
            if matches!(
                e,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                show(t.app_handle(), "main")
            }
        })
        .build(app)?;
    Ok(())
}
pub fn effects(app: &AppHandle, on: bool) {
    for label in ["main", "quick"] {
        let w = win(app, label);
        let _ = w.set_effects(if on {
            Some(
                EffectsBuilder::new()
                    .effect(Effect::Mica)
                    .effect(Effect::Acrylic)
                    .build(),
            )
        } else {
            None
        });
    }
}
pub fn geometry(app: &AppHandle, restore: bool) {
    let w = win(app, "main");
    let state = app.state::<State>();
    let path = &state.geometry;
    if restore {
        if let Ok(bytes) = std::fs::read(path) {
            if let Ok([x, y, width, height]) = serde_json::from_slice::<[i32; 4]>(&bytes) {
                if let Ok(Some(m)) = w.monitor_from_point(x as f64 + 30., y as f64 + 20.) {
                    let a = m.work_area();
                    let width = (width as u32).min(a.size.width);
                    let height = (height as u32).min(a.size.height);
                    let _ = w.set_position(PhysicalPosition::new(
                        x.min(a.position.x + (a.size.width - width) as i32)
                            .max(a.position.x),
                        y.min(a.position.y + (a.size.height - height) as i32)
                            .max(a.position.y),
                    ));
                    let _ = w.set_size(tauri::PhysicalSize::new(width, height));
                }
            }
        }
    } else if !w.is_maximized().unwrap_or(true) && !w.is_minimized().unwrap_or(true) {
        if let (Ok(pos), Ok(size)) = (w.outer_position(), w.inner_size()) {
            let _ = std::fs::write(
                path,
                json!([pos.x, pos.y, size.width, size.height]).to_string(),
            );
        }
    }
}
