use crate::{clipboard::wide, shortcuts::down, Result};
use std::{
    mem::{size_of, zeroed},
    time::Duration,
};
use windows_sys::Win32::{
    Foundation::*,
    UI::{Controls::Dialogs::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
/// Send one Ctrl+V. A user can keep Ctrl+Alt down and tap V repeatedly.
/// One SendInput batch preserves the original modifier state between taps.
pub fn paste_keys(ctrl: bool, left_alt: bool, right_alt: bool) -> Vec<(u16, u32)> {
    let mut keys = Vec::with_capacity(8);
    let alts = [
        (VK_LMENU, left_alt, 0),
        (VK_RMENU, right_alt, KEYEVENTF_EXTENDEDKEY),
    ];
    for (key, held, flags) in alts {
        if held {
            keys.push((key, flags | KEYEVENTF_KEYUP))
        }
    }
    if !ctrl {
        keys.push((VK_CONTROL, 0))
    }
    keys.extend([(VK_V, 0), (VK_V, KEYEVENTF_KEYUP)]);
    if !ctrl {
        keys.push((VK_CONTROL, KEYEVENTF_KEYUP))
    }
    for (key, held, flags) in alts {
        if held {
            keys.push((key, flags))
        }
    }
    keys
}
pub fn paste(target: usize, queue: bool) -> bool {
    unsafe {
        let h = target as HWND;
        if h.is_null() || IsWindow(h) == 0 || IsWindowVisible(h) == 0 {
            return false;
        }
        if GetForegroundWindow() != h && SetForegroundWindow(h) == 0 {
            return false;
        }
        let own = std::process::id();
        let mut pid = 0;
        GetWindowThreadProcessId(h, &mut pid);
        if pid == own {
            return false;
        }
        for attempt in 0..100 {
            if GetForegroundWindow() != h || !crate::clipboard::still_owned() {
                return false;
            }
            let (ctrl, left, right) = (down(VK_CONTROL), down(VK_LMENU), down(VK_RMENU));
            let alt = left || right || down(VK_MENU);
            let blocked = down(VK_SHIFT) || down(VK_LWIN) || down(VK_RWIN);
            // Give a normal tap time to finish. Do not require the user to release
            // Ctrl and Alt between entries, or inject a second user shortcut.
            if !blocked
                && (!down(VK_V) || queue && attempt >= 12)
                && ((!ctrl && !alt) || queue && attempt >= 6 && (!alt || left || right))
            {
                let inputs: Vec<INPUT> = paste_keys(ctrl, left, right)
                    .into_iter()
                    .map(|(key, flags)| INPUT {
                        r#type: INPUT_KEYBOARD,
                        Anonymous: INPUT_0 {
                            ki: KEYBDINPUT {
                                wVk: key,
                                dwFlags: flags,
                                ..zeroed()
                            },
                        },
                    })
                    .collect();
                if GetForegroundWindow() != h {
                    return false;
                }
                let count = inputs.len() as u32;
                let sent = SendInput(count, inputs.as_ptr(), size_of::<INPUT>() as i32);
                if sent != count {
                    return false;
                }
                // Allow the destination to read the clipboard before the worker
                // handles a second queued shortcut.
                if queue {
                    std::thread::sleep(Duration::from_millis(45));
                }
                return true;
            }
            std::thread::sleep(Duration::from_millis(8));
        }
        false
    }
}
pub fn dialog(owner: usize, extension: &str, save: bool) -> Result<Option<std::path::PathBuf>> {
    if !matches!(extension, "echo" | "png" | "webp" | "jpg") {
        return Err("format".into());
    }
    unsafe {
        let mut file = vec![0u16; 32768];
        let ext = wide(extension);
        let filter = wide(&format!("Echo (*.{extension})\0*.{extension}\0"));
        let mut o = OPENFILENAMEW {
            lStructSize: size_of::<OPENFILENAMEW>() as _,
            hwndOwner: owner as HWND,
            lpstrFile: file.as_mut_ptr(),
            nMaxFile: file.len() as _,
            lpstrDefExt: ext.as_ptr(),
            lpstrFilter: filter.as_ptr(),
            Flags: OFN_NOCHANGEDIR
                | OFN_PATHMUSTEXIST
                | if save {
                    OFN_OVERWRITEPROMPT
                } else {
                    OFN_FILEMUSTEXIST
                },
            ..zeroed()
        };
        let ok = if save {
            GetSaveFileNameW(&mut o)
        } else {
            GetOpenFileNameW(&mut o)
        };
        if ok == 0 {
            return if CommDlgExtendedError() == 0 {
                Ok(None)
            } else {
                Err("disk".into())
            };
        }
        let path = std::path::PathBuf::from(String::from_utf16_lossy(
            &file[..file.iter().position(|&i| i == 0).ok_or("format")?],
        ));
        if !path
            .extension()
            .is_some_and(|x| x.eq_ignore_ascii_case(extension))
        {
            return Err("format".into());
        }
        Ok(Some(path))
    }
}
