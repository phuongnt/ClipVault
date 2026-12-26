use crate::{smart, store::Store};
use std::{
    io::{self, Write},
    path::{Path, PathBuf},
    sync::LazyLock,
};
use windows::{
    Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap},
    Media::Ocr::OcrEngine,
    Storage::Streams::DataWriter,
    Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize},
};
pub fn fold(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .map(|c| match c {
            'à' | 'á' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ằ' | 'ắ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ầ' | 'ấ'
            | 'ẩ' | 'ẫ' | 'ậ' => 'a',
            'è' | 'é' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ề' | 'ế' | 'ể' | 'ễ' | 'ệ' => {
                'e'
            }
            'ì' | 'í' | 'ỉ' | 'ĩ' | 'ị' => 'i',
            'đ' => 'd',
            'ò' | 'ó' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ồ' | 'ố' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ờ' | 'ớ'
            | 'ở' | 'ỡ' | 'ợ' => 'o',
            'ù' | 'ú' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ừ' | 'ứ' | 'ử' | 'ữ' | 'ự' => {
                'u'
            }
            'ỳ' | 'ý' | 'ỷ' | 'ỹ' | 'ỵ' => 'y',
            c => c,
        })
        .collect()
}
pub fn ocr(img: image::DynamicImage, lang: &str) -> Result<String, String> {
    unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.map_err(|e| e.to_string())?;
    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            unsafe { RoUninitialize() }
        }
    }
    let _init = Apartment;
    let run = || -> windows::core::Result<String> {
        let engine = if lang.is_empty() {
            OcrEngine::TryCreateFromUserProfileLanguages()?
        } else {
            let language = windows::Globalization::Language::CreateLanguage(&lang.into())?;
            OcrEngine::TryCreateFromLanguage(&language)?
        };
        let max = OcrEngine::MaxImageDimension()?;
        let img = if img.width().max(img.height()) > max {
            img.thumbnail(max, max)
        } else {
            img
        };
        let mut rgba = img.to_rgba8();
        for pixel in rgba.pixels_mut() {
            pixel.0.swap(0, 2);
            pixel.0[3] = 255;
        }
        let writer = DataWriter::new()?;
        writer.WriteBytes(rgba.as_raw())?;
        let bitmap = SoftwareBitmap::CreateCopyFromBuffer(
            &writer.DetachBuffer()?,
            BitmapPixelFormat::Bgra8,
            img.width() as _,
            img.height() as _,
        )?;
        let result = engine.RecognizeAsync(&bitmap)?.join()?;
        let mut lines = vec![];
        for line in result.Lines()? {
            lines.push(line.Text()?.to_string());
        }
        Ok(lines.join("\r\n"))
    };
    run().map_err(|e| format!("Windows OCR: {e}"))
}
pub fn export(store: &Store, id: i64, dir: &Path) -> io::Result<PathBuf> {
    let text = &store
        .rows
        .iter()
        .find(|r| r.0 == id)
        .ok_or(io::ErrorKind::NotFound)?
        .1;
    let mut out = vec![];
    let ext = if let Some((fmt, _)) = store.media.get(&id)
        && *fmt != 15
    {
        let data = store.payload(id).map_err(io::Error::other)?;
        smart::decode(&data, *fmt == 1)
            .ok_or(io::ErrorKind::InvalidData)?
            .write_to(&mut io::Cursor::new(&mut out), image::ImageFormat::Png)
            .map_err(io::Error::other)?;
        "png"
    } else {
        out.extend(text.as_bytes());
        if smart::kind(text) == "JSON" {
            "json"
        } else if text.lines().count() > 1 && text.lines().all(|l| l.contains(',')) {
            "csv"
        } else {
            "txt"
        }
    };
    std::fs::create_dir_all(dir)?;
    for i in 1..=99999 {
        let path = dir.join(format!("ClipVault_{i:04}.{ext}"));
        match std::fs::File::create_new(&path) {
            Ok(mut file) => {
                file.write_all(&out)?;
                return Ok(path);
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}
pub fn tokens(text: &str) -> Vec<crate::Token> {
    static LEX: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(r#"(?m)//[^\n]*|#[^\n]*|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|\b(?:const|let|var|def|fn|return|import|from|pub|use|if|else|for|while|match|class|function|async|await|true|false|null|SELECT|FROM|WHERE)\b|\b[0-9]+(?:\.[0-9]+)?\b"#).unwrap()
    });
    let mut out = vec![];
    for (row, l) in text.lines().take(250).enumerate() {
        let line = l
            .replace('\t', "    ")
            .chars()
            .take(140)
            .collect::<String>();
        let mut end = 0;
        let mut push = |start: usize, stop: usize, tone: i32| {
            if start < stop {
                out.push(crate::Token {
                    row: row as _,
                    col: line[..start].chars().count() as _,
                    value: line[start..stop].into(),
                    tone,
                })
            }
        };
        for m in LEX.find_iter(&line) {
            push(end, m.start(), 0);
            push(
                m.start(),
                m.end(),
                match m.as_str().as_bytes()[0] {
                    b'/' | b'#' => 1,
                    b'"' | b'\'' => 2,
                    b'0'..=b'9' => 3,
                    _ => 4,
                },
            );
            end = m.end();
        }
        push(end, line.len(), 0);
    }
    out
}
#[test]
fn vietnamese() {
    assert_eq!(
        fold("ĐẶNG Thùy Linh • TIẾNG VIỆT"),
        "dang thuy linh • tieng viet"
    );
    assert!(tokens("const x = 42; // abc").iter().any(|t| t.tone == 3));
}

use crate::{Panel, State};
use slint::ComponentHandle;
use std::{cell::RefCell, rc::Rc, time::Duration};
pub fn scan(p: &Panel, st: Rc<RefCell<State>>) {
    if p.get_busy() {
        return;
    }
    let s = st.borrow();
    let Some(id) = s.store.current else { return };
    let Some((fmt, _)) = s.store.media.get(&id) else {
        return;
    };
    let png = *fmt == 1;
    let Ok(bytes) = s.store.payload(id) else {
        return;
    };
    let language = match p.get_lang_index() {
        1 => "vi-VN",
        2 => "en-US",
        _ => "",
    };
    p.set_busy(true);
    p.set_notice("OCR…".into());
    let worker = std::thread::spawn(move || {
        let img = smart::decode(&bytes, png).ok_or("Invalid image")?;
        ocr(img, language)
    });
    drop(s);
    wait_for(p.as_weak(), st, id, worker);
}
fn wait_for(
    w: slint::Weak<Panel>,
    st: Rc<RefCell<State>>,
    id: i64,
    worker: std::thread::JoinHandle<Result<String, String>>,
) {
    slint::Timer::single_shot(Duration::from_millis(60), move || {
        if !worker.is_finished() {
            wait_for(w, st, id, worker);
            return;
        }
        let Some(p) = w.upgrade() else { return };
        p.set_busy(false);
        let mut s = st.borrow_mut();
        let active = s.store.current == Some(id);
        match worker.join() {
            Ok(Ok(text)) if !text.trim().is_empty() => {
                let mut d = s.store.details.get(&id).cloned().unwrap_or_default();
                d.ocr = text.clone();
                if let Err(e) = s.store.label(id, d) {
                    if active {
                        p.set_notice(e.to_string().into());
                    }
                    return;
                }
                if active {
                    p.set_extracted(text.into());
                    p.set_notice("OCR ✓".into());
                }
                s.refresh(&p);
            }
            Ok(Ok(_)) => {
                if active {
                    p.set_notice(
                        if p.get_vi() {
                            "Không nhận ra chữ"
                        } else {
                            "No text detected"
                        }
                        .into(),
                    );
                }
            }
            _ => {
                if active {
                    p.set_notice(
                        if p.get_vi() {
                            "OCR không khả dụng. Thử Auto hoặc cài gói OCR trong Windows."
                        } else {
                            "Try Auto or install the Windows OCR language pack."
                        }
                        .into(),
                    );
                }
            }
        }
    });
}
pub fn directory() -> io::Result<PathBuf> {
    let base = std::env::var_os("USERPROFILE").ok_or(io::ErrorKind::NotFound)?;
    Ok(PathBuf::from(base).join("Downloads").join("ClipVault"))
}
pub fn show(p: &Panel, store: &mut Store, id: i64) {
    let Some(row) = store.rows.iter().find(|r| r.0 == id) else {
        return;
    };
    store.current = Some(id);
    let d = store.details.get(&id).cloned().unwrap_or_default();
    p.set_alias(d.alias.into());
    p.set_group_name(d.group.into());
    p.set_extracted(d.ocr.into());
    p.set_is_photo(store.media.get(&id).is_some_and(|m| m.0 != 15));
    p.set_is_file(store.media.get(&id).is_some_and(|m| m.0 == 15));
    p.set_original(
        row.1
            .chars()
            .take(140)
            .collect::<String>()
            .replace(['\r', '\n'], " ")
            .into(),
    );
    p.set_lines(row.1.lines().take(250).count() as i32);
    p.set_tokens(Rc::new(slint::VecModel::from(tokens(&row.1))).into());
    p.set_detail(true);
}
pub fn save(p: &Panel, store: &mut Store, id: i64) -> Result<(), String> {
    let alias = p.get_alias().trim().trim_start_matches(';').to_lowercase();
    let group = p
        .get_group_name()
        .trim()
        .trim_start_matches('#')
        .to_string();
    if alias.chars().count() > 32
        || group.chars().count() > 40
        || !alias
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
    {
        return Err("Tên nhóm ≤ 40, từ tắt ≤ 32, không có dấu cách trong từ tắt".into());
    }
    if !alias.is_empty()
        && store
            .details
            .iter()
            .any(|(k, d)| *k != id && fold(&d.alias) == fold(&alias))
    {
        return Err("Từ viết tắt đã tồn tại / Shortcut already exists".into());
    }
    let mut d = store.details.get(&id).cloned().unwrap_or_default();
    d.group = group;
    d.alias = alias;
    store.label(id, d).map_err(|e| e.to_string())
}
pub fn supported(index: i32) -> bool {
    if index == 0 {
        return true;
    }
    static AVAILABLE: LazyLock<[bool; 2]> = LazyLock::new(|| {
        std::thread::spawn(|| {
            if unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.is_err() {
                return [false; 2];
            }
            let result = ["vi-VN", "en-US"].map(|tag| {
                windows::Globalization::Language::CreateLanguage(&tag.into())
                    .and_then(|l| OcrEngine::IsLanguageSupported(&l))
                    .unwrap_or(false)
            });
            unsafe { RoUninitialize() };
            result
        })
        .join()
        .unwrap_or_default()
    });
    AVAILABLE[(index - 1) as usize]
}
pub fn expand(s: &str) -> String {
    let mut t = windows_sys::Win32::Foundation::SYSTEMTIME::default();
    unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut t) };
    let mut result = s
        .replace(
            "{{date}}",
            &format!("{:02}/{:02}/{:04}", t.wDay, t.wMonth, t.wYear),
        )
        .replace("{{time}}", &format!("{:02}:{:02}", t.wHour, t.wMinute));
    if result.contains("{{uuid}}")
        && let Ok(uuid) = windows::core::GUID::new()
    {
        result = result.replace("{{uuid}}", &format!("{uuid:?}").to_lowercase())
    }
    result
}
#[test]
fn templates() {
    let x = expand("{{date}} {{time}} {{uuid}}");
    assert_eq!(x.len(), 53);
    assert_ne!(x, expand("{{date}} {{time}} {{uuid}}"));
}
#[test]
fn safe_export() {
    let dir = std::path::PathBuf::from("target").join(format!(
        "file-test-{:?}",
        windows::core::GUID::new().unwrap()
    ));
    let mut s = Store::open(rusqlite::Connection::open_in_memory().unwrap()).unwrap();
    s.add("{\"n\":1}".into()).unwrap();
    let a = export(&s, 1, &dir).unwrap();
    let b = export(&s, 1, &dir).unwrap();
    assert_ne!(a, b);
    assert_eq!(a.extension().unwrap(), "json");
    assert_eq!(std::fs::read_to_string(a).unwrap(), "{\"n\":1}");
}
