#![cfg_attr(not(test), windows_subsystem = "windows")]
mod clipboard;
mod clipboard_formats;
mod encryption;
mod privacy;
mod search;
mod shortcuts;
mod sqlite;
mod storage;
mod windows_integration;
use base64::prelude::*;
type Result<T> = std::result::Result<T, String>;
fn encode(v: &[u8]) -> String {
    BASE64_STANDARD.encode(v)
}
fn decode(v: &str) -> Result<Vec<u8>> {
    BASE64_STANDARD.decode(v).map_err(|_| "format".into())
}
fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
mod commands;
mod desktop;
use commands::{config, output};
use serde_json::{json, Value};
use std::sync::{atomic::AtomicUsize, Mutex};
use storage::Store;
use tauri::{AppHandle, Emitter, Manager, WindowEvent};
struct State {
    store: Mutex<Store>,
    hwnd: usize,
    target: AtomicUsize,
    geometry: std::path::PathBuf,
    qa: bool,
}

fn main() {
    let qa = cfg!(feature = "qa") && std::env::args().any(|a| a == "--self-test");
    let mut builder = tauri::Builder::default();
    if !qa {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _, _| {
            desktop::show(app, "main")
        }));
    }
    let app = builder
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .app_name("Echo")
                .arg("--startup")
                .build(),
        )
        .invoke_handler(tauri::generate_handler![commands::request])
        .setup(move |app| {
            let path = if qa {
                std::env::temp_dir().join(format!("echo-check-{}", now()))
            } else {
                app.path().app_local_data_dir()?
            };
            std::fs::create_dir_all(&path)?;
            let store = Store::open(path.join("history.sqlite").to_str().ok_or("path")?)?;
            let prefs = store.prefs.clone();
            let (hwnd, rx) = shortcuts::start(prefs.clone())?;
            app.manage(State {
                store: Mutex::new(store),
                hwnd,
                target: AtomicUsize::new(0),
                geometry: path.join("window.json"),
                qa,
            });
            // Each WebView requests state on mount. Build them only after the
            // history store and clipboard listener have been registered.
            for config in app.config().app.windows.iter().filter(|w| !w.create) {
                let window = tauri::WebviewWindowBuilder::from_config(app.handle(), config)?;
                #[cfg(feature = "qa")]
                let window = if qa {
                    window.initialization_script(
                        "window.__startupFailures = 0; window.addEventListener('unhandledrejection', () => window.__startupFailures++);"
                    )
                } else { window };
                window.build()?;
            }
            let handle = app.handle().clone();
            #[cfg(feature = "qa")]
            if qa {
                let win = desktop::win(&handle, "main");
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(2));
                    let _ = win.eval(include_str!("../../tests/native.js"));
                });
            }
            desktop::geometry(&handle, true);
            if prefs["glass"] == true {
                desktop::effects(&handle, true)
            }
            desktop::win(&handle, "hud").set_ignore_cursor_events(true)?;
            let tray_ok = desktop::tray(&handle, prefs["language"] == "en").is_ok();
            if !tray_ok {
                app.state::<State>().store.lock().unwrap().status["tray"] = json!(false);
            }
            if !tray_ok
                || prefs["ready"] != true
                || !(storage::flag(&prefs, "background", true)
                    && std::env::args().any(|a| a == "--startup"))
            {
                desktop::win(&handle, "main").show()?;
            }
            std::thread::spawn(move || {
                for e in rx {
                    if let Err(msg) = desktop::handle(&handle, e) {
                        desktop::notice(&handle, &msg)
                    }
                }
            });
            Ok(())
        })
        .on_window_event(|w, e| {
            if let WindowEvent::CloseRequested { api, .. } = e {
                api.prevent_close();
                if w.label() == "main" {
                    desktop::geometry(w.app_handle(), false);
                    let exit = w.state::<State>().store.lock().unwrap().prefs["exit"] == true
                        || w.app_handle().tray_by_id("echo").is_none();
                    if exit {
                        w.app_handle().exit(0);
                        return;
                    }
                }
                let _ = w.hide();
            }
            if w.label() == "quick" && matches!(e, WindowEvent::Focused(false)) {
                let _ = w.hide();
            }
        })
        .build(tauri::generate_context!());
    match app {
        Ok(app) => app.run(|app, e| {
            if matches!(e, tauri::RunEvent::Exit) {
                shortcuts::stop();
                if app.try_state::<State>().is_some() && app.get_webview_window("main").is_some() {
                    desktop::geometry(app, false)
                }
            }
        }),
        Err(e) => {
            if qa {
                let _ = std::fs::write("echo-check.log", format!("{e}"));
            } else {
                unsafe {
                    windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW(std::ptr::null_mut(),clipboard::wide("Echo не вдалося запустити. Перевірте WebView2 та доступ до локальних даних.\nEcho could not start. Check WebView2 and local storage access.").as_ptr(),windows_sys::w!("Echo"),16);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
