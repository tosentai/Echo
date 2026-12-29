use crate::{
    clipboard_formats::Clip,
    desktop::{changed, notice, show, win},
    storage::flag,
    *,
};
use serde::Deserialize;
use std::sync::atomic::Ordering::SeqCst;
use tauri_plugin_autostart::ManagerExt;
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum Request {
    #[cfg(feature = "qa")]
    QaReport {
        message: String,
    },
    State,
    Find {
        query: search::Search,
    },
    Detail {
        id: String,
    },
    Picture {
        id: String,
    },
    Clipboard,
    Show {
        page: String,
    },
    Action {
        index: usize,
    },
    Refresh,
    Settings {
        prefs: Value,
    },
    Folders {
        folders: Value,
    },
    Snippets {
        snippets: Value,
    },
    Edit {
        id: String,
        change: Value,
    },
    Remove {
        id: String,
    },
    Undo,
    Clear {
        kind: String,
    },
    Queue {
        ids: Vec<String>,
    },
    Skip {
        index: usize,
    },
    SaveQueue {
        folder: String,
    },
    Output {
        id: String,
        text: Option<String>,
        plain: bool,
        paste: bool,
        consume: bool,
    },
    Open {
        id: String,
        folder: bool,
    },
    Save {
        ext: String,
        bytes: String,
    },
    Load,
    Export {
        scope: String,
    },
    Import {
        data: Value,
    },
}
fn summary(c: &Clip) -> Value {
    json!({"id":c.id,"kind":c.kind,"text":c.text.chars().take(130).collect::<String>(),"app":c.app,"icon":c.icon,"time":c.time,"favorite":c.favorite,"pinned":c.pinned,"uses":c.uses})
}
pub fn config(s: &mut Store, p: Value) -> Result<()> {
    s.configure(p, s.folders.clone(), s.snippets.clone())
}
pub fn output(
    app: &AppHandle,
    st: &State,
    id: &str,
    text: Option<String>,
    plain: bool,
    paste: bool,
    target: usize,
    consume: bool,
) -> Result<()> {
    let (c, img) = if let Some(text) = text {
        (
            Clip {
                text,
                ..Default::default()
            },
            vec![],
        )
    } else {
        let mut s = st.store.lock().unwrap();
        let c = s.items.get(id).cloned().ok_or("missing")?;
        let png = if c.kind == "image" {
            s.image(id)?
        } else {
            vec![]
        };
        (c, png)
    };
    clipboard::write(st.hwnd, &c, &img, plain)?;
    let quick = win(app, "quick");
    if quick.is_visible().unwrap_or(false) {
        let _ = quick.hide();
    }
    let ok = !paste || windows_integration::paste(target, consume);
    let mut s = st.store.lock().unwrap();
    s.finish_queue_paste(id, consume && ok);
    let saved = if ok {
        if let Some(mut c) = s.items.get(id).cloned() {
            c.uses = c.uses.saturating_add(1);
            if flag(&s.prefs, "bump", false) {
                c.time = now()
            }
            s.save(c, &[])
        } else {
            Ok(())
        }
    } else {
        Ok(())
    };
    drop(s);
    changed(app);
    saved?;
    if !ok {
        notice(app, "manual")
    } else {
        notice(app, "copied")
    }
    Ok(())
}
fn dispatch(w: tauri::WebviewWindow, r: Request) -> Result<Value> {
    let app = w.app_handle();
    let st = app.state::<crate::State>();
    let owner = || w.hwnd().map(|h| h.0 as usize).map_err(|_| "native");
    use Request::*;
    match r {
        #[cfg(feature = "qa")]
        QaReport { message } if st.qa => {
            std::fs::write("qa-result.txt", message).unwrap();
            return Ok(Value::Null);
        }
        State => {
            let startup = app.autolaunch().is_enabled().unwrap_or(false);
            let s = st.store.lock().unwrap();
            let queue = s
                .queue
                .iter()
                .filter_map(|id| s.items.get(id).map(summary))
                .collect::<Vec<_>>();
            return Ok(
                json!({"prefs":s.prefs,"folders":s.folders,"snippets":s.snippets,"queue":queue,"done":s.done,"previous":s.previous,"collect":s.collect,"ctrlQueue":s.ctrl_queue()&&shortcuts::ctrl_ready(),"paused":s.paused,"private":s.private,"status":s.status,"count":s.items.len(),"startup":startup,"fts":s.fts,"bytes":s.items.values().map(|i|i.size).sum::<usize>()}),
            );
        }
        Find { query } => {
            let mut s = st.store.lock().unwrap();
            let fts = s.fts;
            let ids = query.find(&mut s.db, fts)?;
            return Ok(Value::Array(
                ids.iter()
                    .filter_map(|id| s.items.get(id).map(summary))
                    .collect(),
            ));
        }
        Detail { id } => {
            let s = st.store.lock().unwrap();
            let mut c = s.items.get(&id).cloned().ok_or("missing")?;
            drop(s);
            let rich = !c.html.is_empty() || !c.rtf.is_empty();
            c.html.clear();
            c.rtf.clear();
            let mut v = json!(c);
            v["rich"] = json!(rich);
            if c.kind == "file" {
                let path = c.paths.first().unwrap_or(&c.text);
                if path.as_bytes().get(1) == Some(&b':') && path.len() < 256 {
                    v["fileIcon"] = json!(clipboard::icon(path))
                }
            }
            return Ok(v);
        }
        Picture { id } => return Ok(json!(encode(&st.store.lock().unwrap().image(&id)?))),
        Clipboard => {
            let p = st.store.lock().unwrap().prefs.clone();
            return Ok(json!(clipboard::read(st.hwnd, &p, true)?
                .map(|(c, _)| c.text)
                .unwrap_or_default()));
        }
        Action { index } => {
            desktop::action(app, index)?;
            return Ok(Value::Null);
        }
        Show { page } => {
            show(app, &page);
            return Ok(Value::Null);
        }
        Refresh => shortcuts::update(st.store.lock().unwrap().prefs.clone()),
        Settings { mut prefs } => {
            if !prefs.is_object() {
                return Err("format".into());
            }
            if let Some(enabled) = prefs["startup"].as_bool() {
                if enabled {
                    app.autolaunch().enable()
                } else {
                    app.autolaunch().disable()
                }
                .map_err(|_| "startupError")?;
                prefs.as_object_mut().unwrap().remove("startup");
            }
            let mut s = st.store.lock().unwrap();
            let old = s.prefs.clone();
            prefs["paused"] = json!(s.paused);
            config(&mut s, prefs.clone())?;
            s.prune()?;
            drop(s);
            if old["replace"] != prefs["replace"] || old["keys"] != prefs["keys"] {
                shortcuts::update(prefs.clone())
            }
            if old["language"] != prefs["language"] {
                if let Some(t) = app.tray_by_id("echo") {
                    let _ = t.set_menu(Some(
                        desktop::menu(app, prefs["language"] == "en").map_err(|_| "native")?,
                    ));
                }
            }
            if old["glass"] != prefs["glass"] {
                desktop::effects(app, prefs["glass"] == true)
            }
        }
        Output {
            id,
            text,
            plain,
            paste,
            consume,
        } => {
            let target = if w.label() == "quick" {
                st.target.load(SeqCst)
            } else {
                0
            };
            output(app, &st, &id, text, plain, paste, target, consume)?;
            return Ok(Value::Null);
        }
        Save { ext, bytes } => {
            let bytes = decode(&bytes)?;
            if let Some(path) = windows_integration::dialog(owner()?, &ext, true)? {
                std::fs::write(path, bytes).map_err(|_| "disk")?;
                return Ok(json!(true));
            }
            return Ok(json!(false));
        }
        Load => {
            if let Some(path) = windows_integration::dialog(owner()?, "echo", false)? {
                if path.metadata().map_err(|_| "disk")?.len() > 268435456 {
                    return Err("size".into());
                }
                return Ok(json!(encode(&std::fs::read(path).map_err(|_| "disk")?)));
            }
            return Ok(Value::Null);
        }
        Open { id, folder } => {
            let c = st
                .store
                .lock()
                .unwrap()
                .items
                .get(&id)
                .cloned()
                .ok_or("missing")?;
            let path = c.paths.first().unwrap_or(&c.text).trim();
            if c.kind == "file" {
                let p = std::path::Path::new(path);
                if !p.is_absolute() || !p.exists() {
                    return Err("missing".into());
                }
                if folder {
                    std::process::Command::new("explorer.exe")
                        .arg("/select,")
                        .arg(p)
                        .spawn()
                        .map_err(|_| "missing")?;
                    return Ok(Value::Null);
                }
            } else if c.kind != "link" || clipboard_formats::classify(path) != "link" {
                return Err("format".into());
            }
            unsafe {
                if windows_sys::Win32::UI::Shell::ShellExecuteW(
                    owner()? as _,
                    std::ptr::null(),
                    clipboard::wide(path).as_ptr(),
                    std::ptr::null(),
                    std::ptr::null(),
                    1,
                ) as isize
                    <= 32
                {
                    return Err("missing".into());
                }
            }
        }
        other => {
            let mut s = st.store.lock().unwrap();
            match other {
                Folders { folders } => {
                    let (p, t) = (s.prefs.clone(), s.snippets.clone());
                    s.configure(p, folders, t)?
                }
                Snippets { snippets } => {
                    let (p, f) = (s.prefs.clone(), s.folders.clone());
                    s.configure(p, f, snippets)?
                }
                Edit { id, change } => {
                    let mut c = s.items.get(&id).cloned().ok_or("missing")?;
                    if let Some(b) = change["favorite"].as_bool() {
                        c.favorite = b
                    }
                    if let Some(b) = change["pinned"].as_bool() {
                        c.pinned = b
                    }
                    if let Ok(v) = serde_json::from_value(change["tags"].clone()) {
                        c.tags = v
                    }
                    if let Ok(v) = serde_json::from_value(change["folders"].clone()) {
                        c.folders = v
                    }
                    s.save(c, &[])?
                }
                Remove { id } => s.remove(&[id], true)?,
                Undo => {
                    if let Some((c, png)) = s.undo.take() {
                        s.save(c, &png)?
                    }
                }
                Clear { kind } => {
                    let ids = s
                        .items
                        .values()
                        .filter(|c| kind == "reset" || kind == "all" || c.kind == kind)
                        .map(|c| c.id.clone())
                        .collect::<Vec<_>>();
                    s.remove(&ids, false)?;
                    if kind == "reset" {
                        s.configure(json!({}), json!([]), json!([]))?;
                        s.paused = false;
                        s.private = false;
                        s.collect = false;
                        s.done = 0;
                        s.previous.clear();
                        shortcuts::update(json!({}));
                        drop(s);
                        let _ = std::fs::remove_file(&st.geometry);
                        let _ = app.autolaunch().disable();
                        let _ = app.emit("reset", ());
                        changed(app);
                        return Ok(Value::Null);
                    }
                }
                Queue { ids } => {
                    if ids.is_empty() || s.queue.is_empty() {
                        s.done = 0
                    }
                    s.queue = ids
                        .into_iter()
                        .filter(|id| s.items.contains_key(id))
                        .collect()
                }
                Skip { index } => s.skip(index),
                SaveQueue { folder } => {
                    for id in s.queue.clone() {
                        if let Some(mut c) = s.items.get(&id).cloned() {
                            if !c.folders.contains(&folder) {
                                c.folders.push(folder.clone());
                                s.save(c, &[])?
                            }
                        }
                    }
                }
                Export { scope } => {
                    let mut items = vec![];
                    let mut total = 0;
                    if scope != "snippets" {
                        for c in s
                            .items
                            .values()
                            .filter(|c| {
                                scope == "all"
                                    || scope == "history"
                                    || scope == "folders" && !c.folders.is_empty()
                                    || scope == "favorite" && c.favorite
                            })
                            .cloned()
                            .collect::<Vec<_>>()
                        {
                            total += c.size;
                            if total > 100 * 1048576 {
                                return Err("size".into());
                            }
                            let png = if c.kind == "image" {
                                encode(&s.image(&c.id)?)
                            } else {
                                String::new()
                            };
                            items.push(json!([c, png]))
                        }
                    }
                    return Ok(
                        json!({"version":1,"items":items,"folders":if scope=="snippets"{json!([])}else{s.folders.clone()},"snippets":if scope=="all"||scope=="snippets"{s.snippets.clone()}else{json!([])}}),
                    );
                }
                Import { data } => {
                    if data["version"] != 1 {
                        return Err("format".into());
                    }
                    let mut folders = s.folders.clone();
                    let mut snips = s.snippets.clone();
                    for (v, k) in [(&mut folders, "folders"), (&mut snips, "snippets")] {
                        for x in data[k].as_array().ok_or("format")? {
                            if !x["id"].is_string()
                                || !x["name"].is_string()
                                || k == "snippets" && !x["text"].is_string()
                            {
                                return Err("format".into());
                            }
                            if k == "snippets"
                                && ["shortcut", "tags", "category"]
                                    .iter()
                                    .any(|key| !x[key].is_string())
                                || k == "folders"
                                    && (!x["icon"].is_string() || !x["color"].is_string())
                            {
                                return Err("format".into());
                            }
                            let list = v.as_array_mut().ok_or("format")?;
                            if list.iter().all(|o| o["id"] != x["id"]) {
                                list.push(x.clone())
                            }
                        }
                    }
                    let clips: Vec<(Clip, String)> =
                        serde_json::from_value(data["items"].clone()).map_err(|_| "format")?;
                    let p = s.prefs.clone();
                    s.configure(p, folders, snips)?;
                    for (mut c, b) in clips {
                        let png = decode(&b)?;
                        if c.kind == "image" {
                            let (img, _) = Clip::image(&png, false, 128 * 1048576)?;
                            c.thumb = img.thumb;
                        }
                        c.identify(&png);
                        if !s.items.contains_key(&c.id) {
                            s.save(c, &png)?
                        }
                    }
                    s.prune()?;
                }
                _ => unreachable!(),
            }
        }
    }
    changed(app);
    Ok(Value::Null)
}
#[tauri::command]
pub async fn request(window: tauri::WebviewWindow, request: Request) -> Result<Value> {
    tauri::async_runtime::spawn_blocking(move || dispatch(window, request))
        .await
        .map_err(|_| "native")?
}
