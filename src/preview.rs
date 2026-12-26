use super::*;
use slint::{
    Model,
    platform::{Key, WindowEvent},
};
pub fn run(p: Panel) -> Result<(), Box<dyn std::error::Error>> {
    std::panic::set_hook(Box::new(|info| {
        eprintln!("{info}");
        std::process::exit(2)
    }));
    let mut store = store::Store::open(rusqlite::Connection::open_in_memory()?)?;
    for text in [
        "Kế hoạch tuần mới",
        "Báo cáo quý IV",
        "Xem lại tài liệu trước buổi họp",
        "Cảm ơn bạn đã liên hệ!",
        "https://example.org/guide/windows",
        "Ghi chú dự án · ClipVault",
        "Chào bạn, hẹn gặp lúc 14:30.",
    ] {
        store.add(text.into())?;
    }
    store.edit(6, "pin")?;
    store.capture(smart::files(&["C:\\Demo\\ClipVault.txt".to_string()]).unwrap())?;
    store.capture(sample())?;
    store.label(
        6,
        store::Details {
            group: "Dự án".into(),
            alias: "cv".into(),
            ..Default::default()
        },
    )?;
    store.add("const name = \"ClipVault\";\nlet size = 42; // demo".into())?;
    store.queue = vec![6, 5];
    let state = Rc::new(RefCell::new(State {
        store,
        query: String::new(),
        target: 0,
    }));
    state.borrow().refresh(&p);
    if std::env::args().any(|s| s == "--ai-test") {
        return crate::ai_test::run(p, state);
    }
    let weak = p.as_weak();
    let preview_state = state.clone();
    p.on_search(move |s| {
        let mut st = state.borrow_mut();
        st.query = s.to_string();
        st.refresh(&weak.unwrap());
    });
    p.show()?;
    p.invoke_reset();
    if std::env::args().any(|x| x == "--media-test") {
        media_test(&p);
        preview_state.borrow().refresh(&p);
    }
    let weak = p.as_weak();
    Timer::single_shot(Duration::from_millis(700), move || {
        let p = weak.unwrap();
        let snap = |name: &str| {
            let data = p.window().take_snapshot().unwrap();
            let mut encoder = png::Encoder::new(
                std::fs::File::create(name).unwrap(),
                data.width(),
                data.height(),
            );
            encoder.set_color(png::ColorType::Rgba);
            encoder
                .write_header()
                .unwrap()
                .write_image_data(data.as_bytes())
                .unwrap();
        };
        snap("preview.png");
        for (id, path) in [(6, "target/snippets.png"), (9, "target/ocr.png")] {
            productivity::show(&p, &mut preview_state.borrow_mut().store, id);
            snap(path);
            p.invoke_reset();
        }
        p.set_rules(true);
        snap("target/rules.png");
        p.set_rules(false);
        productivity::show(&p, &mut preview_state.borrow_mut().store, 10);
        snap("target/detail.png");
        p.invoke_reset();
        if std::env::args().any(|s| s == "--ocr-test") {
            let img = image::open("preview.png").unwrap();
            std::thread::spawn(move || {
                for (i, lang) in ["", "vi-VN", "en-US"].into_iter().enumerate() {
                    if !productivity::supported(i as i32) {
                        eprintln!("Unavailable: {lang}");
                        continue;
                    }
                    let r = productivity::ocr(img.clone(), lang);
                    eprintln!(
                        "OCR {lang}: {:?}",
                        r.as_ref().map(|s| s.chars().take(95).collect::<String>())
                    );
                }
            })
            .join()
            .unwrap();
        }
        p.set_tools(true);
        snap("target/tools.png");
        p.set_tools(false);
        p.set_settings(true);
        snap("target/settings.png");
        p.set_settings(false);
        p.invoke_reset();
        let calls = Rc::new(RefCell::new(Vec::new()));
        let captured = calls.clone();
        p.on_action(move |a, _| captured.borrow_mut().push(a.to_string()));
        if p.window().scale_factor() == 1.0 {
            use slint::platform::PointerEventButton;
            snap("target/restored.png");
            let position = slint::LogicalPosition::new(80., 248.);
            p.window()
                .dispatch_event(WindowEvent::PointerMoved { position });
            p.window().dispatch_event(WindowEvent::PointerPressed {
                position,
                button: PointerEventButton::Right,
            });
            p.window().dispatch_event(WindowEvent::PointerReleased {
                position,
                button: PointerEventButton::Right,
            });
            snap("target/click.png");
            assert!(p.get_tools());
            assert_eq!(p.get_selected(), 1);
            assert!(calls.borrow().is_empty());
            p.invoke_reset();
        }
        for key in [
            SharedString::from(Key::DownArrow),
            SharedString::from(Key::UpArrow),
            SharedString::from("hẹn"),
            SharedString::from(Key::Return),
            SharedString::from(Key::Escape),
        ] {
            p.window()
                .dispatch_event(WindowEvent::KeyPressed { text: key.clone() });
            p.window()
                .dispatch_event(WindowEvent::KeyReleased { text: key.clone() });
            assert_eq!(
                p.get_selected(),
                if key == SharedString::from(Key::DownArrow) {
                    1
                } else {
                    0
                }
            );
        }
        assert_eq!(*calls.borrow(), ["paste", "hide"]);
        assert_eq!(p.get_items().row_count(), 1);
        let mut bench = State {
            store: store::Store::open(rusqlite::Connection::open_in_memory().unwrap()).unwrap(),
            query: "mẫu".into(),
            target: 0,
        };
        bench.store.rows = (0..500)
            .map(|i| {
                (
                    i,
                    format!("Mẫu văn bản số {i} · Kiểm tra bộ nhớ và tìm kiếm"),
                    false,
                )
            })
            .collect();
        let now = std::time::Instant::now();
        for _ in 0..100 {
            bench.refresh(&p);
        }
        eprintln!(
            "500 rows: average search + model update {:?}",
            now.elapsed() / 100
        );
        assert_eq!(p.get_items().row_count(), 500);
        if std::env::args().any(|s| s == "--monitors") {
            monitors(&p);
        }
        slint::quit_event_loop().unwrap();
    });
    slint::run_event_loop_until_quit()?;
    Ok(())
}
fn monitors(p: &Panel) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};
    unsafe extern "system" fn visit(m: HMONITOR, _: HDC, _: *mut RECT, ctx: LPARAM) -> i32 {
        let monitors = unsafe { &mut *(ctx as *mut Vec<HMONITOR>) };
        monitors.push(m);
        1
    }
    unsafe {
        let mut list: Vec<HMONITOR> = vec![];
        EnumDisplayMonitors(
            null_mut(),
            null(),
            Some(visit),
            (&mut list as *mut Vec<HMONITOR>) as _,
        );
        let RawWindowHandle::Win32(win) =
            p.window().window_handle().window_handle().unwrap().as_raw()
        else {
            unreachable!()
        };
        let hwnd = win.hwnd.get() as HWND;
        for mon in list {
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as _,
                ..Default::default()
            };
            assert_ne!(GetMonitorInfoW(mon, &mut info), 0);
            let r = info.rcWork;
            let stub = CreateWindowExW(
                0,
                windows_sys::w!("STATIC"),
                null(),
                WS_POPUP,
                r.left + 40,
                r.top + 40,
                80,
                80,
                null_mut(),
                null_mut(),
                null_mut(),
                null_mut(),
            );
            assert!(!stub.is_null());
            focus(p, stub as usize);
            DestroyWindow(stub);
            let mut b = RECT::default();
            GetWindowRect(hwnd, &mut b);
            assert_eq!(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONULL), mon);
            eprintln!(
                "work area {}x{} actual window at {},{} size {}x{}",
                r.right - r.left,
                r.bottom - r.top,
                b.left,
                b.top,
                b.right - b.left,
                b.bottom - b.top
            );
            assert!(
                b.left >= r.left && b.right <= r.right && b.top >= r.top && b.bottom <= r.bottom
            );
        }
    }
}

fn sample() -> smart::Clip {
    let pixels = image::RgbImage::from_fn(160, 112, |x, y| {
        image::Rgb(if y > 80 - (x as i32 - 50).unsigned_abs() / 3 {
            [32, 130, 124]
        } else if (x as i32 - 105).pow(2) + (y as i32 - 30).pow(2) < 225 {
            [255, 180, 88]
        } else {
            [100, 192, 245]
        })
    });
    let mut buffer = std::io::Cursor::new(Vec::new());
    pixels
        .write_to(&mut buffer, image::ImageFormat::Bmp)
        .unwrap();
    smart::picture(buffer.into_inner()[14..].to_vec(), false).unwrap()
}
fn media_test(p: &Panel) {
    use std::ptr::null_mut;
    use windows_sys::Win32::{
        System::DataExchange::GetClipboardSequenceNumber, UI::WindowsAndMessaging::*,
    };
    unsafe {
        let window = || {
            CreateWindowExW(
                0,
                windows_sys::w!("STATIC"),
                std::ptr::null(),
                WS_POPUP,
                0,
                0,
                1,
                1,
                null_mut(),
                null_mut(),
                null_mut(),
                null_mut(),
            )
        };
        let sender = window();
        let receiver = window();
        assert!(!sender.is_null() && !receiver.is_null());
        let check = || {
            read(receiver, GetClipboardSequenceNumber() as _, true, true)
                .unwrap()
                .unwrap()
        };
        let mut st = State {
            store: store::Store::open(rusqlite::Connection::open_in_memory().unwrap()).unwrap(),
            query: String::new(),
            target: 0,
        };
        let file = std::env::current_exe().unwrap().display().to_string();
        for clip in [sample(), smart::files(&[file]).unwrap()] {
            assert!(copy_bytes(sender, clip.format, &clip.bytes));
            let got = check();
            assert_eq!(got.format, clip.format);
            assert_eq!(got.text, clip.text);
            assert!(
                read(receiver, GetClipboardSequenceNumber() as _, false, false)
                    .unwrap()
                    .is_none()
            );
            st.store.capture(got).unwrap();
            st.action(p, sender, "paste", 0);
            assert_eq!(check().text, clip.text);
        }
        st.store.add("A".into()).unwrap();
        st.store.add("B".into()).unwrap();
        st.action(p, sender, "queue", 1);
        st.action(p, sender, "queue", 0);
        st.action(p, sender, "next", 0);
        assert_eq!(check().text, "A");
        st.action(p, sender, "queue", 1);
        st.action(p, sender, "reverse", 0);
        st.action(p, sender, "next", 0);
        assert_eq!(check().text, "A");
        st.action(p, sender, "queue", 1);
        st.action(p, sender, "merge", 0);
        assert_eq!(check().text, "B\r\nA");
        st.action(p, sender, "lower", 0);
        assert_eq!(check().text, "b");
        st.store.add("Demo {{uuid}}".into()).unwrap();
        st.action(p, sender, "detail", 0);
        p.set_alias("thu".into());
        p.set_group_name("Dự án".into());
        st.action(p, sender, "save-tags", 0);
        st.query = ";thu".into();
        st.refresh(p);
        assert_eq!(p.get_items().row_count(), 1);
        st.action(p, sender, "paste", 0);
        let actual = check().text;
        assert!(actual.starts_with("Demo ") && !actual.contains("uuid"));
        eprintln!("PASS: alias -> expanded UUID -> Windows clipboard");
        assert!(copy(sender, "ClipVault · Phase 3"));
        DestroyWindow(sender);
        DestroyWindow(receiver);
        p.set_reverse(false);
        p.show().unwrap();
        p.invoke_reset();
        eprintln!("PASS Windows DIB, CF_HDROP, FIFO/LIFO, merge, transform");
    }
}
