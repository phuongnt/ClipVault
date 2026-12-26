use std::collections::HashSet;
pub struct Clip {
    pub text: String,
    pub format: u32,
    pub bytes: Vec<u8>,
    pub thumb: Vec<u8>,
}
impl From<String> for Clip {
    fn from(text: String) -> Self {
        Self {
            text,
            format: 13,
            bytes: vec![],
            thumb: vec![],
        }
    }
}
pub fn files(names: &[String]) -> Option<Clip> {
    if names.is_empty()
        || names.len() > 512
        || names
            .iter()
            .any(|s| s.is_empty() || s.contains(['\0', '\r', '\n']))
    {
        return None;
    }
    let mut data = vec![0u8; 20];
    data[0] = 20;
    data[16] = 1;
    for name in names {
        for c in name.encode_utf16().chain([0]) {
            data.extend(c.to_le_bytes())
        }
    }
    data.extend([0, 0]);
    Some(Clip {
        text: names.join("\r\n"),
        format: 15,
        bytes: data,
        thumb: vec![],
    })
}
pub fn picture(bytes: Vec<u8>, png: bool) -> Option<Clip> {
    let img = decode(&bytes, png)?;
    let (w, h) = (img.width(), img.height());
    let small = img
        .resize(48, 48, image::imageops::FilterType::Nearest)
        .to_rgba8();
    let mut thumb = image::RgbaImage::new(48, 48);
    image::imageops::overlay(
        &mut thumb,
        &small,
        ((48 - small.width()) / 2).into(),
        ((48 - small.height()) / 2).into(),
    );
    Some(Clip {
        text: format!("{w} × {h} px"),
        format: if png { 1 } else { 8 },
        bytes,
        thumb: thumb.into_raw(),
    })
}

pub fn decode(bytes: &[u8], png: bool) -> Option<image::DynamicImage> {
    use image::{GenericImageView, ImageDecoder};
    use std::io::Cursor;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(16384);
    limits.max_image_height = Some(16384);
    limits.max_alloc = Some(64 * 1024 * 1024);
    let img = if png {
        let mut reader =
            image::ImageReader::with_format(Cursor::new(&bytes), image::ImageFormat::Png);
        reader.limits(limits);
        reader.decode().ok()?
    } else {
        let mut decoder =
            image::codecs::bmp::BmpDecoder::new_without_file_header(Cursor::new(&bytes)).ok()?;
        decoder.set_limits(limits).ok()?;
        if decoder.total_bytes() > 64 * 1024 * 1024 {
            return None;
        }
        image::DynamicImage::from_decoder(decoder).ok()?
    };
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 || w as u64 * h as u64 > 16_777_216 {
        return None;
    }
    Some(img)
}
pub fn kind(text: &str) -> &'static str {
    let s = text.trim();
    if s.starts_with("https://") || s.starts_with("http://") {
        return "URL";
    }
    if let Some(c) = s.strip_prefix('#')
        && matches!(c.len(), 3 | 6 | 8)
        && c.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return "HEX";
    }
    if s.starts_with(['{', '[']) && serde_json::from_str::<serde_json::Value>(s).is_ok() {
        return "JSON";
    }
    if s.contains('@') && s.contains('.') && !s.contains(char::is_whitespace) {
        return "Email";
    }
    if s.as_bytes().get(1..3) == Some(b":\\") || s.starts_with("\\\\") {
        return "Path";
    }
    if [
        "fn ",
        "def ",
        "import ",
        "const ",
        "function ",
        "SELECT ",
        "let ",
        "class ",
    ]
    .iter()
    .any(|prefix| s.starts_with(prefix))
    {
        return "Code";
    }
    "Text"
}
pub fn transform(s: &str, op: &str) -> Option<String> {
    Some(match op {
        "upper" => s.to_uppercase(),
        "lower" => s.to_lowercase(),
        "trim" => s.lines().map(str::trim).collect::<Vec<_>>().join("\r\n"),
        "unique" => {
            let mut seen = HashSet::new();
            s.lines()
                .filter(|l| seen.insert(*l))
                .collect::<Vec<_>>()
                .join("\r\n")
        }
        "sort" => {
            let mut lines: Vec<_> = s.lines().collect();
            lines.sort();
            lines.join("\r\n")
        }
        "pretty" | "compact" => {
            let v = serde_json::from_str::<serde_json::Value>(s).ok()?;
            if op == "pretty" {
                serde_json::to_string_pretty(&v).ok()?
            } else {
                serde_json::to_string(&v).ok()?
            }
        }
        "clean" if kind(s) == "URL" => {
            let (base, fragment) = s.split_at(s.find('#').unwrap_or(s.len()));
            if let Some((path, q)) = base.split_once('?') {
                let keep = q
                    .split('&')
                    .filter(|p| {
                        let key = p.split('=').next().unwrap().to_ascii_lowercase();
                        !key.starts_with("utm_") && !matches!(key.as_str(), "gclid" | "fbclid")
                    })
                    .collect::<Vec<_>>()
                    .join("&");
                format!(
                    "{path}{}{keep}{fragment}",
                    if keep.is_empty() { "" } else { "?" }
                )
            } else {
                s.to_owned()
            }
        }
        "plain" => s.to_owned(),
        _ => return None,
    })
}
pub fn join(lines: &[&str], separator: i32) -> String {
    match separator {
        1 => lines.join(", "),
        2 => lines.join(" "),
        3 => serde_json::to_string(lines).unwrap_or_default(),
        _ => lines.join("\r\n"),
    }
}
#[test]
fn smart_text() {
    assert_eq!(kind("#11ffaa"), "HEX");
    assert_eq!(kind("{\"n\":1}"), "JSON");
    assert_eq!(transform("a\nb\na", "unique").unwrap(), "a\r\nb");
    assert_eq!(
        transform("https://a/?utm_source=a&b=2#c", "clean").unwrap(),
        "https://a/?b=2#c"
    );
    assert_eq!(join(&["a", "b"], 3), r#"["a","b"]"#);
    assert!(transform("{bad", "pretty").is_none());
}
#[test]
fn file_list() {
    let f = files(&["C:\\tệp.txt".into(), "D:\\2".into()]).unwrap();
    assert_eq!(f.bytes[16], 1);
    assert!(f.bytes.ends_with(&[0; 4]));
    assert!(files(&["x\0a".into()]).is_none());
}
