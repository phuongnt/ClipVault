use serde_json::{Value, json};
use std::{
    ffi::c_void,
    ptr::{null, null_mut},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
use windows_sys::{Win32::Networking::WinHttp::*, w};
type Result<T> = std::result::Result<T, String>;
pub const PROVIDERS: [(&str, &str, &str); 6] = [
    ("OpenAI", "https://api.openai.com/v1", "gpt-5.4-mini"),
    (
        "Gemini",
        "https://generativelanguage.googleapis.com/v1beta/openai",
        "gemini-3.1-flash-lite",
    ),
    (
        "OpenRouter",
        "https://openrouter.ai/api/v1",
        "openai/gpt-5.4-mini",
    ),
    ("Ollama", "http://127.0.0.1:11434/v1", ""),
    ("LM Studio", "http://127.0.0.1:1234/v1", ""),
    ("Custom", "", ""),
];
pub struct Config {
    pub provider: usize,
    pub base: String,
    pub model: String,
    pub key: String,
}
pub struct Endpoint {
    host: String,
    port: u16,
    secure: bool,
    path: String,
}
impl Config {
    pub fn endpoint(&self) -> Result<Endpoint> {
        let base = self.base.trim_end_matches('/');
        let invalid = "Invalid API base URL";
        let (secure, rest) = if let Some(v) = base.strip_prefix("https://") {
            (true, v)
        } else {
            (false, base.strip_prefix("http://").ok_or(invalid)?)
        };
        let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
        let (host, port) = if let Some((h, p)) = authority.split_once(':') {
            (h, p.parse::<u16>().map_err(|_| invalid)?)
        } else {
            (authority, if secure { 443 } else { 80 })
        };
        if port == 0
            || host.is_empty()
            || !host
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b))
            || !path
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_./".contains(&b))
            || path.contains("..")
        {
            return Err(invalid.into());
        }
        if self.provider != 5 && base != PROVIDERS.get(self.provider).ok_or(invalid)?.1 {
            return Err(invalid.into());
        }
        if !secure && !matches!(host, "localhost" | "127.0.0.1") {
            return Err("HTTPS required outside localhost".into());
        }
        if self.key.len() > 4096 || !self.key.bytes().all(|b| b.is_ascii_graphic()) {
            return Err("Invalid API key".into());
        }
        if self.model.trim().is_empty() || self.model.len() > 200 {
            return Err("Enter model ID".into());
        }
        Ok(Endpoint {
            host: host.into(),
            port,
            secure,
            path: if path.is_empty() {
                "/chat/completions".into()
            } else {
                format!("/{path}/chat/completions")
            },
        })
    }
}
struct Handle(*mut c_void);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            WinHttpCloseHandle(self.0);
        }
    }
}
fn handle(p: *mut c_void) -> Result<Handle> {
    if p.is_null() {
        Err(net())
    } else {
        Ok(Handle(p))
    }
}
fn net() -> String {
    format!(
        "WinHTTP · {}",
        std::io::Error::last_os_error().raw_os_error().unwrap_or(0)
    )
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
#[derive(Default)]
struct Stream {
    pending: Vec<u8>,
    usage: Option<u64>,
    ended: bool,
    answer: bool,
    received: usize,
    json: bool,
}
impl Stream {
    fn packet(&mut self, raw: &[u8], send: &mut impl FnMut(&str)) -> Result<()> {
        let s = std::str::from_utf8(raw)
            .map_err(|_| "Invalid UTF-8")?
            .trim();
        let data = if self.json {
            s
        } else if let Some(s) = s.strip_prefix("data:") {
            s.trim()
        } else {
            return Ok(());
        };
        if data == "[DONE]" {
            self.ended = true;
            return Ok(());
        }
        if data.is_empty() {
            return Ok(());
        }
        let v: Value = serde_json::from_str(data).map_err(|_| "Invalid JSON response")?;
        if v.get("error").is_some() {
            return Err("Provider returned an error".into());
        }
        if let Some(n) = v["usage"]["total_tokens"].as_u64() {
            self.usage = Some(n)
        }
        let item = &v["choices"][0];
        if matches!(
            item["finish_reason"].as_str(),
            Some("length" | "content_filter")
        ) {
            return Err("Incomplete response".into());
        }
        if let Some(s) = item["delta"]["content"]
            .as_str()
            .or_else(|| item["message"]["content"].as_str())
            && !s.is_empty()
        {
            self.answer = true;
            send(s);
        }
        Ok(())
    }
    fn feed(&mut self, data: &[u8], send: &mut impl FnMut(&str)) -> Result<()> {
        self.received += data.len();
        if self.received > 4 * 1024 * 1024 {
            return Err("Response too large".into());
        }
        self.pending.extend(data);
        if !self.json && self.pending.iter().find(|b| !b.is_ascii_whitespace()) == Some(&b'{') {
            self.json = true
        }
        if !self.json
            && let Some(end) = self.pending.iter().rposition(|b| *b == b'\n')
        {
            let mut block = std::mem::take(&mut self.pending);
            self.pending = block.split_off(end + 1);
            for line in block.split(|b| *b == b'\n') {
                self.packet(line, send)?;
            }
        }
        Ok(())
    }
    fn finish(mut self, send: &mut impl FnMut(&str)) -> Result<Option<u64>> {
        let rest = std::mem::take(&mut self.pending);
        self.packet(&rest, send)?;
        if !self.answer || (!self.ended && !self.json) {
            return Err("Empty or interrupted response".into());
        }
        Ok(self.usage)
    }
}
pub fn run(
    config: Config,
    system: &str,
    input: &str,
    cancel: &AtomicBool,
    mut send: impl FnMut(&str),
) -> Result<Option<u64>> {
    let ep = config.endpoint()?;
    if config.provider < 3 && config.key.is_empty() {
        return Err("Missing API key".into());
    }
    let mut body = json!({"model":config.model,"stream":true,"messages":[{"role":"system","content":system},{"role":"user","content":input}]});
    if config.provider < 3 {
        body["stream_options"] = json!({"include_usage":true});
    }
    let data = body.to_string();
    let mut hdr = String::from("Content-Type: application/json\r\nAccept: text/event-stream\r\n");
    if !config.key.is_empty() {
        hdr.push_str(&format!("Authorization: Bearer {}\r\n", config.key))
    }
    let start = Instant::now();
    let guard = || {
        if cancel.load(Ordering::Relaxed) {
            Err("Cancelled")
        } else if start.elapsed() > Duration::from_secs(180) {
            Err("Timeout")
        } else {
            Ok(())
        }
    };
    unsafe {
        let session = handle(WinHttpOpen(
            w!("ClipVault/0.4"),
            if ep.secure {
                WINHTTP_ACCESS_TYPE_DEFAULT_PROXY
            } else {
                WINHTTP_ACCESS_TYPE_NO_PROXY
            },
            null(),
            null(),
            0,
        ))?;
        if WinHttpSetTimeouts(session.0, 5000, 8000, 12000, 45000) == 0 {
            return Err(net());
        }
        let conn = handle(WinHttpConnect(
            session.0,
            wide(&ep.host).as_ptr(),
            ep.port,
            0,
        ))?;
        let req = handle(WinHttpOpenRequest(
            conn.0,
            w!("POST"),
            wide(&ep.path).as_ptr(),
            null(),
            null(),
            null(),
            if ep.secure { WINHTTP_FLAG_SECURE } else { 0 },
        ))?;
        let policy = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
        if WinHttpSetOption(
            req.0,
            WINHTTP_OPTION_REDIRECT_POLICY,
            (&policy as *const u32).cast(),
            4,
        ) == 0
        {
            return Err(net());
        }
        guard()?;
        if WinHttpSendRequest(
            req.0,
            wide(&hdr).as_ptr(),
            u32::MAX,
            data.as_ptr().cast(),
            data.len() as _,
            data.len() as _,
            0,
        ) == 0
            || WinHttpReceiveResponse(req.0, null_mut()) == 0
        {
            return Err(net());
        }
        let mut status = 0u32;
        let mut len = 4;
        if WinHttpQueryHeaders(
            req.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            (&mut status as *mut u32).cast(),
            &mut len,
            null_mut(),
        ) == 0
        {
            return Err(net());
        }
        if status != 200 {
            return Err(format!(
                "HTTP {status} · {}",
                match status {
                    401 | 403 => "API key / access",
                    404 => "Endpoint / model",
                    429 => "Rate limit / quota",
                    300..=399 => "Redirect blocked",
                    _ => "Check provider and model",
                }
            ));
        }
        let mut parser = Stream::default();
        let mut buf = [0u8; 8192];
        while !parser.ended {
            guard()?;
            let mut n = 0;
            if WinHttpReadData(req.0, buf.as_mut_ptr().cast(), buf.len() as _, &mut n) == 0 {
                return Err(net());
            }
            if n == 0 {
                break;
            }
            parser.feed(&buf[..n as usize], &mut send)?;
        }
        parser.finish(&mut send)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn streaming() {
        let mut out = String::new();
        let mut f = |s: &str| out.push_str(s);
        let mut stream = Stream::default();
        for b in "data: {\"choices\":[{\"delta\":{\"content\":\"Chào\"}}]}\r\n\ndata: {\"usage\":{\"total_tokens\":21}}\n\ndata: [DONE]\n".as_bytes(){stream.feed(&[*b],&mut f).unwrap();}
        assert_eq!(stream.finish(&mut f).unwrap(), Some(21));
        assert_eq!(out, "Chào");
    }
    #[test]
    fn validation() {
        for bad in [
            "http://example.org",
            "https://user@host",
            "http://127.0.0.1:1@a",
            "https://a/v1?key=x",
            "https://a/../x",
        ] {
            assert!(
                Config {
                    provider: 5,
                    base: bad.into(),
                    model: "abc".into(),
                    key: String::new()
                }
                .endpoint()
                .is_err()
            );
        }
    }
}

#[test]
fn offline_errors() {
    use std::io::{Read, Write};
    for (status, body, expect) in [
        (401, "", "401"),
        (429, "", "429"),
        (302, "", "Redirect blocked"),
        (200, "data: {\"choices\":[]}\n", "interrupted"),
        (200, "data: {\n", "Invalid JSON"),
    ] {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}/v1", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            let mut b = [0; 4096];
            socket
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            let mut len = 0;
            loop {
                let n = socket.read(&mut b[len..]).unwrap();
                assert_ne!(n, 0);
                len += n;
                if let Some(i) = b[..len].windows(4).position(|s| s == b"\r\n\r\n") {
                    let headers = String::from_utf8_lossy(&b[..i]).to_lowercase();
                    let size: usize = headers
                        .lines()
                        .find_map(|l| l.strip_prefix("content-length: "))
                        .unwrap()
                        .parse()
                        .unwrap();
                    if len >= i + 4 + size {
                        break;
                    }
                }
            }
            let _ = write!(
                socket,
                "HTTP/1.1 {status} Test\r\nLocation: http://127.0.0.1:1/\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        });
        let c = Config {
            provider: 5,
            base,
            model: "test".into(),
            key: String::new(),
        };
        let error = run(c, "a", "b", &AtomicBool::new(false), |_| {}).unwrap_err();
        assert!(error.contains(expect), "expected {expect}, got {error}");
    }
}
