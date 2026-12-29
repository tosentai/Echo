//! Only run against an empty Windows clipboard on a disposable test desktop.
#[test]
#[ignore]
fn native_clipboard_round_trip() {
    use super::*;
    use crate::shortcuts;
    use serde_json::json;
    use std::sync::atomic::Ordering;
    let (hwnd, events) = shortcuts::start(json!({})).unwrap();
    assert_eq!(
        unsafe { CountClipboardFormats() },
        0,
        "Refusing to overwrite an occupied clipboard"
    );
    for text in [
        "Echo — український текст",
        "https://example.com",
        "#39c",
        "fn main() {}",
    ] {
        let c = Clip {
            text: text.to_string(),
            ..Default::default()
        };
        write(hwnd, &c, &[], false).unwrap();
        assert!(read(hwnd, &json!({}), false).unwrap().is_none());
        assert_eq!(read(hwnd, &json!({}), true).unwrap().unwrap().0.text, text);
    }
    let text = Clip {
        text: "Echo".into(),
        rtf: encode(br"{\rtf1 Echo}"),
        html: encode(b"<b>Echo</b>"),
        ..Default::default()
    };
    write(hwnd, &text, &[], false).unwrap();
    {
        let _g = Guard::open(hwnd as _).unwrap();
        assert!(get(fmt("HTML Format"), 100)
            .unwrap()
            .starts_with(b"<b>Echo</b>"));
        assert!(get(fmt("Rich Text Format"), 100)
            .unwrap()
            .starts_with(br"{\rtf1 Echo}"));
    }
    let path = std::env::current_exe()
        .unwrap()
        .to_string_lossy()
        .to_string();
    let files = Clip {
        text: path.clone(),
        paths: vec![path],
        ..Default::default()
    };
    write(hwnd, &files, &[], false).unwrap();
    assert!(has(15));
    let img = serialize_image(
        &image::DynamicImage::new_rgba8(32, 24),
        image::ImageFormat::Png,
    )
    .unwrap();
    write(hwnd, &Clip::default(), &img, false).unwrap();
    {
        let _g = Guard::open(hwnd as _).unwrap();
        assert!(get(fmt("PNG"), 65536).unwrap().starts_with(&img));
        assert!(has(8));
        put(fmt("CanIncludeInClipboardHistory"), &[0; 4]).unwrap();
        assert!(blocked());
        unsafe {
            EmptyClipboard();
        }
    }
    assert!(events
        .try_iter()
        .any(|e| matches!(e, shortcuts::Event::Copy)));
    assert_ne!(OWN.load(Ordering::Relaxed), 0);
    shortcuts::stop();
}
