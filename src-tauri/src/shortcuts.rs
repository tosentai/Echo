use crate::{storage::flag, Result};
use serde_json::{json, Value};
use std::{
    mem::zeroed,
    ptr::{null, null_mut},
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering::*},
        mpsc, Mutex, OnceLock,
    },
};
use windows_sys::Win32::{
    Foundation::*,
    System::{DataExchange::*, LibraryLoader::GetModuleHandleW, Threading::GetCurrentThreadId},
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
static THREAD: AtomicU32 = AtomicU32::new(0);
static HELD: AtomicBool = AtomicBool::new(false);
// Never register Ctrl+V as a permanent global hotkey. The shared V hook
// handles real presses only while the queue owns paste.
pub const CTRL_QUEUE: usize = 100;
static CTRL_ACTIVE: AtomicBool = AtomicBool::new(false);
static HOOK_READY: AtomicBool = AtomicBool::new(false);
pub fn ctrl_ready() -> bool {
    CTRL_ACTIVE.load(Acquire) && HOOK_READY.load(Acquire)
}
fn refresh_hook() {
    unsafe {
        PostThreadMessageW(THREAD.load(Relaxed), WM_APP + 3, 0, 0);
    }
}
static WIN_FALLBACK: AtomicBool = AtomicBool::new(false);
static QUEUE_FALLBACK: AtomicBool = AtomicBool::new(false);
static HAS_ITEMS: AtomicBool = AtomicBool::new(false);
pub fn queue_available(available: bool, automatic: bool) {
    HAS_ITEMS.store(available, Release);
    if CTRL_ACTIVE.swap(available && automatic, AcqRel) != (available && automatic) {
        refresh_hook();
    }
}
static CONFIG: Mutex<Value> = Mutex::new(Value::Null);
static EVENTS: OnceLock<mpsc::Sender<Event>> = OnceLock::new();
pub enum Event {
    Copy,
    Action(usize, usize),
    Status(Value),
    HookChanged,
    Refresh,
}
pub const KEYS: [(&str, &str); 8] = [
    ("quick", "Ctrl+Shift+V"),
    ("collect", "Ctrl+Alt+C"),
    ("next", "Ctrl+Alt+V"),
    ("skip", "Ctrl+Alt+S"),
    ("queue", "Ctrl+Alt+Q"),
    ("main", "Ctrl+Alt+E"),
    ("pause", "Ctrl+Alt+P"),
    ("private", "Ctrl+Alt+I"),
];
pub fn parse(s: &str) -> Option<(u32, u32)> {
    let s = s.to_ascii_uppercase();
    let mut parts = s.split('+');
    let key = parts.next_back()?;
    let mut mods = 0;
    for p in parts {
        mods |= match p {
            "CTRL" => MOD_CONTROL,
            "SHIFT" => MOD_SHIFT,
            "ALT" => MOD_ALT,
            _ => return None,
        }
    }
    if mods == 0
        || key.len() != 1
        || !key.as_bytes()[0].is_ascii_alphanumeric()
        || mods == MOD_CONTROL && matches!(key, "V" | "C" | "X")
    {
        return None;
    }
    Some((mods | MOD_NOREPEAT, key.as_bytes()[0] as u32))
}
pub fn down(k: u16) -> bool {
    unsafe { GetAsyncKeyState(k as i32) < 0 }
}
pub fn filter(held: bool, up: bool, matched: bool, others: bool) -> (bool, bool, bool) {
    if held {
        return (!up, true, false);
    }
    if !up && matched && !others {
        (true, true, true)
    } else {
        (false, false, false)
    }
}
pub fn chord(
    mods: u32,
    win_fallback: bool,
    queue_fallback: bool,
    has_items: bool,
) -> Option<usize> {
    if win_fallback && mods == MOD_WIN {
        Some(0)
    } else if queue_fallback && has_items && mods == (MOD_CONTROL | MOD_ALT) {
        Some(2)
    } else {
        None
    }
}
// Route physical V events only. The keyboard callback never reads or writes the clipboard.
pub(crate) fn route_v(mods: u32, up: bool) -> bool {
    let action = if mods == MOD_CONTROL && ctrl_ready() {
        Some(CTRL_QUEUE)
    } else {
        chord(
            mods,
            WIN_FALLBACK.load(Relaxed),
            QUEUE_FALLBACK.load(Relaxed),
            HAS_ITEMS.load(Acquire),
        )
    };
    let (held, swallow, fire) = filter(HELD.load(Relaxed), up, action.is_some(), false);
    if let Some(index) = action.filter(|_| fire) {
        if unsafe {
            PostThreadMessageW(
                THREAD.load(Relaxed),
                WM_APP + 2,
                index,
                GetForegroundWindow() as isize,
            )
        } == 0
        {
            return false;
        }
    }
    HELD.store(held, Relaxed);
    // Finish swallowing the physical key-up even if this was the last item.
    if up
        && swallow
        && !CTRL_ACTIVE.load(Acquire)
        && !WIN_FALLBACK.load(Relaxed)
        && !QUEUE_FALLBACK.load(Relaxed)
    {
        refresh_hook();
    }
    swallow
}
unsafe extern "system" fn hook(code: i32, w: usize, l: isize) -> isize {
    if code == HC_ACTION as i32 {
        let info = &*(l as *const KBDLLHOOKSTRUCT);
        if info.vkCode == VK_V as u32 && info.flags & LLKHF_INJECTED == 0 {
            let mods = (down(VK_CONTROL) as u32) * MOD_CONTROL
                | (down(VK_SHIFT) as u32) * MOD_SHIFT
                | (down(VK_MENU) as u32) * MOD_ALT
                | ((down(VK_LWIN) || down(VK_RWIN)) as u32) * MOD_WIN;
            // Editing a snippet, search or settings inside Echo must not drain the queue.
            if mods == MOD_CONTROL && !HELD.load(Relaxed) {
                if !ctrl_ready() {
                    return CallNextHookEx(null_mut(), code, w, l);
                }
                let mut pid = 0;
                GetWindowThreadProcessId(GetForegroundWindow(), &mut pid);
                if pid == 0 || pid == std::process::id() {
                    return CallNextHookEx(null_mut(), code, w, l);
                }
            }
            if route_v(mods, info.flags & LLKHF_UP != 0) {
                return 1;
            }
        }
    }
    CallNextHookEx(null_mut(), code, w, l)
}
fn send(e: Event) {
    if let Some(tx) = EVENTS.get() {
        let _ = tx.send(e);
    }
}
unsafe extern "system" fn window(hwnd: HWND, msg: u32, w: usize, l: isize) -> isize {
    match msg {
        WM_CLIPBOARDUPDATE => send(Event::Copy),
        WM_HOTKEY => send(Event::Action(
            if w == 99 { 0 } else { w },
            GetForegroundWindow() as usize,
        )),
        WM_POWERBROADCAST if w == 18 || w == 7 => {
            PostThreadMessageW(THREAD.load(Relaxed), WM_APP + 1, 0, 0);
        }
        WM_TIMER => send(Event::Refresh),
        _ => {}
    }
    DefWindowProcW(hwnd, msg, w, l)
}
pub fn update(v: Value) {
    *CONFIG.lock().unwrap() = v;
    unsafe {
        PostThreadMessageW(THREAD.load(Relaxed), WM_APP + 1, 0, 0);
    }
}
pub fn stop() {
    unsafe {
        PostThreadMessageW(THREAD.load(Relaxed), WM_QUIT, 0, 0);
    }
}
unsafe fn unregister(hwnd: HWND, h: &mut HHOOK) {
    for id in 0..KEYS.len() {
        UnregisterHotKey(hwnd, id as i32);
    }
    UnregisterHotKey(hwnd, 99);
    if !h.is_null() {
        UnhookWindowsHookEx(*h);
        *h = null_mut()
    }
    HOOK_READY.store(false, Release);
    HELD.store(false, Relaxed)
}
pub fn start(config: Value) -> Result<(usize, mpsc::Receiver<Event>)> {
    let (tx, rx) = mpsc::channel();
    EVENTS.set(tx).map_err(|_| "native")?;
    let (ready, init) = mpsc::channel();
    std::thread::spawn(move || unsafe {
        THREAD.store(GetCurrentThreadId(), Relaxed);
        let hinstance = GetModuleHandleW(null());
        let class = crate::clipboard::wide("EchoClipboardEvents");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(window),
            lpszClassName: class.as_ptr(),
            hInstance: hinstance,
            ..zeroed()
        };
        RegisterClassW(&wc);
        let hwnd = CreateWindowExW(
            0,
            class.as_ptr(),
            class.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            hinstance,
            null(),
        );
        if hwnd.is_null() {
            return;
        }
        let mut listen = AddClipboardFormatListener(hwnd) != 0;
        let _ = ready.send(hwnd as usize);
        let taskbar = RegisterWindowMessageW(windows_sys::w!("TaskbarCreated"));
        SetTimer(hwnd, 1, 3600000, None);
        let mut h = null_mut();
        let mut m: MSG = zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            if m.message == WM_APP + 1 || m.message == taskbar {
                if !listen {
                    listen = AddClipboardFormatListener(hwnd) != 0;
                }
                unregister(hwnd, &mut h);
                let prefs = CONFIG.lock().unwrap().clone();
                let mut failed = vec![];
                let mut backup = false;
                for (i, (key, default)) in KEYS.iter().enumerate() {
                    let text = prefs["keys"][key].as_str().unwrap_or(default);
                    if !parse(text)
                        .is_some_and(|(mods, k)| RegisterHotKey(hwnd, i as i32, mods, k) != 0)
                    {
                        failed.push(*key);
                        if i == 0 && text != *default {
                            backup =
                                RegisterHotKey(hwnd, 0, MOD_NOREPEAT | MOD_CONTROL | MOD_SHIFT, 86)
                                    != 0
                        }
                    }
                }
                let replace = flag(&prefs, "replace", false);
                let need_win = replace && RegisterHotKey(hwnd, 99, MOD_WIN | MOD_NOREPEAT, 86) == 0;
                let next = prefs["keys"]["next"].as_str().unwrap_or(KEYS[2].1);
                // Do not override another action deliberately assigned this chord.
                let need_next = failed.contains(&"next")
                    && parse(next) == parse(KEYS[2].1)
                    && !KEYS.iter().any(|(key, default)| {
                        *key != "next"
                            && parse(prefs["keys"][key].as_str().unwrap_or(default)) == parse(next)
                    });
                WIN_FALLBACK.store(need_win, Relaxed);
                QUEUE_FALLBACK.store(need_next, Relaxed);
                if need_win || need_next || CTRL_ACTIVE.load(Acquire) {
                    h = SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook), hinstance, 0);
                }
                HOOK_READY.store(!h.is_null(), Release);
                let next_hook = need_next && !h.is_null();
                if next_hook {
                    failed.retain(|key| *key != "next");
                }
                let mode = if !replace {
                    "off"
                } else if !need_win {
                    "registered"
                } else if h.is_null() {
                    "failed"
                } else {
                    "hook"
                };
                send(Event::Status(
                    json!({"listen":listen,"mode":mode,"failed":failed,"backup":backup,"nextHook":next_hook}),
                ));
            } else if m.message == WM_APP + 3 {
                let wanted = CTRL_ACTIVE.load(Acquire)
                    || WIN_FALLBACK.load(Relaxed)
                    || QUEUE_FALLBACK.load(Relaxed);
                if wanted && h.is_null() {
                    h = SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook), hinstance, 0);
                } else if !wanted && !h.is_null() && !HELD.load(Relaxed) {
                    UnhookWindowsHookEx(h);
                    h = null_mut();
                }
                HOOK_READY.store(!h.is_null(), Release);
                send(Event::HookChanged);
            } else if m.message == WM_APP + 2 {
                send(Event::Action(m.wParam, m.lParam as usize))
            } else {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
        unregister(hwnd, &mut h);
        RemoveClipboardFormatListener(hwnd);
        DestroyWindow(hwnd);
    });
    let hwnd = init.recv().map_err(|_| "native")?;
    update(config);
    Ok((hwnd, rx))
}
