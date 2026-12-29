use crate::{
    clipboard_formats::{serialize_image, Clip},
    encode, privacy,
    storage::{flag, num},
    Result,
};
use serde_json::Value;
use std::{
    mem::{size_of, zeroed},
    ptr::null_mut,
    sync::atomic::{AtomicU32, Ordering},
    time::Duration,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{DataExchange::*, Memory::*, Threading::*},
    UI::{Shell::*, WindowsAndMessaging::*},
};
static OWN: AtomicU32 = AtomicU32::new(0);
pub fn still_owned() -> bool {
    unsafe { GetClipboardSequenceNumber() == OWN.load(Ordering::Acquire) }
}
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
struct Guard;
impl Guard {
    fn open(hwnd: HWND) -> Result<Self> {
        for ms in [0, 6, 12, 24, 48, 80] {
            std::thread::sleep(Duration::from_millis(ms));
            if unsafe { OpenClipboard(hwnd) } != 0 {
                return Ok(Self);
            }
        }
        Err("busy".into())
    }
}
impl Drop for Guard {
    fn drop(&mut self) {
        unsafe {
            CloseClipboard();
        }
    }
}
fn fmt(s: &str) -> u32 {
    unsafe { RegisterClipboardFormatW(wide(s).as_ptr()) }
}
fn has(id: u32) -> bool {
    unsafe { IsClipboardFormatAvailable(id) != 0 }
}
fn get(id: u32, limit: usize) -> Result<Vec<u8>> {
    unsafe {
        let h = GetClipboardData(id);
        if h.is_null() {
            return Err("format".into());
        }
        let n = GlobalSize(h);
        if n > limit {
            return Err("size".into());
        }
        let p = GlobalLock(h);
        if p.is_null() {
            return Err("format".into());
        }
        let v = std::slice::from_raw_parts(p as *const u8, n).to_vec();
        GlobalUnlock(h);
        Ok(v)
    }
}
fn blocked() -> bool {
    has(fmt("ExcludeClipboardContentFromMonitorProcessing"))
        || has(fmt("Clipboard Viewer Ignore"))
        || ["CanIncludeInClipboardHistory", "CanUploadToCloudClipboard"]
            .iter()
            .any(|name| {
                let id = fmt(name);
                has(id)
                    && get(id, 128)
                        .map(|v| v.len() < 4 || v[..4] == [0; 4])
                        .unwrap_or(true)
            })
}
fn unicode(bytes: &[u8]) -> String {
    String::from_utf16_lossy(
        &bytes
            .chunks_exact(2)
            .map(|b| u16::from_le_bytes([b[0], b[1]]))
            .take_while(|&x| x != 0)
            .collect::<Vec<_>>(),
    )
}
pub fn source(hwnd: HWND) -> String {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return String::new();
        }
        let mut buf = vec![0u16; 32768];
        let mut n = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut n);
        CloseHandle(h);
        if ok == 0 {
            return String::new();
        }
        String::from_utf16_lossy(&buf[..n as usize])
    }
}
pub fn basename(path: &str) -> String {
    path.rsplit('\\').next().unwrap_or("").to_string()
}
pub fn icon(path: &str) -> String {
    use std::{
        collections::HashMap,
        sync::{LazyLock, Mutex},
    };
    static CACHE: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(Default::default);
    if path.is_empty() || path.starts_with("\\\\") {
        return String::new();
    }
    if let Some(v) = CACHE.lock().unwrap().get(path) {
        return v.clone();
    }
    unsafe {
        let mut info: SHFILEINFOW = zeroed();
        if SHGetFileInfoW(
            wide(path).as_ptr(),
            0,
            &mut info,
            size_of::<SHFILEINFOW>() as _,
            SHGFI_ICON
                | SHGFI_SMALLICON
                | if path.to_ascii_lowercase().ends_with(".exe") {
                    0
                } else {
                    SHGFI_USEFILEATTRIBUTES
                },
        ) == 0
        {
            return String::new();
        }
        let dc = CreateCompatibleDC(null_mut());
        let mut bmi: BITMAPINFO = zeroed();
        bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as _;
        bmi.bmiHeader.biWidth = 20;
        bmi.bmiHeader.biHeight = -20;
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        let mut p = null_mut();
        let bmp = CreateDIBSection(dc, &bmi, DIB_RGB_COLORS, &mut p, null_mut(), 0);
        let mut result = String::new();
        if !p.is_null() {
            let old = SelectObject(dc, bmp);
            DrawIconEx(dc, 0, 0, info.hIcon, 20, 20, 0, null_mut(), DI_NORMAL);
            GdiFlush();
            let mut bytes = std::slice::from_raw_parts(p as *const u8, 1600).to_vec();
            for pixel in bytes.chunks_exact_mut(4) {
                pixel.swap(0, 2)
            }
            SelectObject(dc, old);
            DeleteObject(bmp);
            if let Some(png) = image::RgbaImage::from_raw(20, 20, bytes) {
                if let Ok(img) = serialize_image(&png.into(), image::ImageFormat::Png) {
                    result = encode(&img)
                }
            }
        }
        DeleteDC(dc);
        DestroyIcon(info.hIcon);
        let mut cache = CACHE.lock().unwrap();
        if cache.len() > 256 {
            cache.clear()
        }
        cache.insert(path.into(), result.clone());
        result
    }
}
pub fn read(hwnd: usize, prefs: &Value, variable: bool) -> Result<Option<(Clip, Vec<u8>)>> {
    let guard = Guard::open(hwnd as HWND)?;
    let seq = unsafe { GetClipboardSequenceNumber() };
    if (!variable
        && (seq == OWN.load(Ordering::Acquire) || unsafe { GetClipboardOwner() } as usize == hwnd))
        || blocked()
    {
        return Ok(None);
    }
    let path = source(unsafe { GetClipboardOwner() });
    let app = basename(&path);
    let skip = prefs["exclude"].as_str().unwrap_or("");
    if privacy::excluded(&app, skip)
        || privacy::excluded(&basename(&source(unsafe { GetForegroundWindow() })), skip)
    {
        return Ok(None);
    }
    let limit = num(prefs, "entry", 2).clamp(1, 32) as usize * 1048576;
    let max = num(prefs, "image", 24).clamp(1, 128) as usize * 1048576;
    let (mut c, mut png) = (Clip::default(), vec![]);
    if has(15) && !variable {
        unsafe {
            let h = GetClipboardData(15);
            let count = DragQueryFileW(h, u32::MAX, null_mut(), 0);
            if count > 4096 {
                return Err("size".into());
            }
            for i in 0..count {
                let mut buf = vec![0; 32768];
                let n = DragQueryFileW(h, i, buf.as_mut_ptr(), 32768);
                if n > 0 {
                    c.paths.push(String::from_utf16_lossy(&buf[..n as usize]))
                }
            }
        }
        c.text = c.paths.join("\r\n");
        c.kind = "file".into();
        drop(guard);
    } else if has(13) {
        c.text = unicode(&get(13, limit)?);
        if !variable {
            for (name, field) in [
                ("HTML Format", &mut c.html),
                ("Rich Text Format", &mut c.rtf),
            ] {
                let id = fmt(name);
                if has(id) {
                    let mut bytes = get(id, limit)?;
                    if let Some(n) = bytes.iter().position(|&v| v == 0) {
                        bytes.truncate(n + 1);
                    }
                    if flag(prefs, "protect", true)
                        && privacy::sensitive(&String::from_utf8_lossy(&bytes))
                    {
                        return Ok(None);
                    }
                    *field = encode(&bytes)
                }
            }
        }
        drop(guard);
    } else if !variable && (has(fmt("PNG")) || has(8) || has(17)) {
        let id = if has(fmt("PNG")) {
            fmt("PNG")
        } else if has(8) {
            8
        } else {
            17
        };
        let bytes = get(id, max)?;
        drop(guard);
        (c, png) = Clip::image(&bytes, id == 8 || id == 17, max)?;
    } else {
        return Ok(None);
    }
    if c.text.trim().is_empty() || flag(prefs, "protect", true) && privacy::sensitive(&c.text) {
        return Ok(None);
    }
    if c.kind.is_empty() {
        c.kind = crate::clipboard_formats::classify(&c.text).into()
    }
    if !variable
        && prefs["disabled"]
            .as_array()
            .is_some_and(|v| v.iter().any(|k| k == &c.kind))
    {
        return Ok(None);
    }
    c.app = app;
    c.icon = icon(&path);
    Ok(Some((c, png)))
}
fn put(id: u32, bytes: &[u8]) -> Result<()> {
    unsafe {
        let h = GlobalAlloc(GMEM_MOVEABLE, bytes.len());
        if h.is_null() {
            return Err("memory".into());
        }
        let p = GlobalLock(h);
        if p.is_null() {
            GlobalFree(h);
            return Err("memory".into());
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), p.cast(), bytes.len());
        GlobalUnlock(h);
        if SetClipboardData(id, h).is_null() {
            GlobalFree(h);
            return Err("busy".into());
        }
        Ok(())
    }
}
fn utf16(text: &str) -> Vec<u8> {
    wide(text).into_iter().flat_map(u16::to_le_bytes).collect()
}
pub fn write(hwnd: usize, c: &Clip, picture: &[u8], plain: bool) -> Result<()> {
    let mut formats = vec![];
    if !picture.is_empty() {
        let img = image::load_from_memory(picture).map_err(|_| "format")?;
        let bitmap = serialize_image(&img, image::ImageFormat::Bmp)?;
        formats.push((fmt("PNG"), picture.to_vec()));
        formats.push((8, bitmap[14..].to_vec()));
    } else {
        if !plain && !c.paths.is_empty() {
            let mut h = vec![0; 20];
            h[0] = 20;
            h[16] = 1;
            for path in &c.paths {
                if !std::path::Path::new(path).exists() {
                    return Err("missing".into());
                }
                h.extend(utf16(path))
            }
            h.extend([0, 0]);
            formats.push((15, h))
        }
        formats.push((13, utf16(&c.text)));
        if !plain {
            for (name, v) in ["HTML Format", "Rich Text Format"]
                .into_iter()
                .zip(c.rich())
            {
                if !v.is_empty() {
                    formats.push((fmt(name), v))
                }
            }
        }
    }
    let guard = Guard::open(hwnd as HWND)?;
    if unsafe { EmptyClipboard() } == 0 {
        return Err("busy".into());
    }
    for (id, v) in formats {
        put(id, &v)?;
        OWN.store(unsafe { GetClipboardSequenceNumber() }, Ordering::Release);
    }
    drop(guard);
    // Some clipboard formats are finalized when Windows closes the clipboard.
    if unsafe { GetClipboardOwner() } as usize == hwnd {
        OWN.store(unsafe { GetClipboardSequenceNumber() }, Ordering::Release);
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../tests/clipboard.rs"]
mod native_tests;
