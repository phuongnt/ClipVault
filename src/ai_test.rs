use super::*;
use std::{
    io::{Read, Write},
    net::TcpListener,
};
fn server() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for socket in listener.incoming().take(24) {
            let mut sock = socket.unwrap();
            sock.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut buf = vec![];
            let mut tmp = [0; 2048];
            let body = loop {
                let n = sock.read(&mut tmp).unwrap();
                assert!(n > 0);
                buf.extend(&tmp[..n]);
                if let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    let headers = String::from_utf8_lossy(&buf[..end]).to_lowercase();
                    assert!(headers.contains("authorization: bearer sample-only"));
                    assert!(headers.starts_with("post /v1/chat/completions "));
                    let len: usize = headers
                        .lines()
                        .find_map(|s| s.strip_prefix("content-length: "))
                        .unwrap()
                        .parse()
                        .unwrap();
                    if buf.len() >= end + 4 + len {
                        break serde_json::from_slice::<serde_json::Value>(
                            &buf[end + 4..end + 4 + len],
                        )
                        .unwrap();
                    }
                }
            };
            assert_eq!(body["messages"].as_array().unwrap().len(), 2);
            assert_eq!(body["messages"][1]["content"], "The update is ready.");
            let part = |s: &str| {
                format!(
                    "data: {}\n\n",
                    serde_json::json!({"choices":[{"delta":{"content":s}}]})
                )
            };
            let first = part("Bản cập nhật ");
            let last = format!(
                "{}data: {{\"usage\":{{\"total_tokens\":17}}}}\n\ndata: [DONE]\n\n",
                part("đã sẵn sàng.")
            );
            write!(sock,"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",first.len()+last.len(),first).unwrap();
            std::thread::sleep(Duration::from_millis(50));
            sock.write_all(last.as_bytes()).unwrap();
        }
    });
    format!("http://{address}/v1")
}
fn snap(p: &Panel, file: &str) {
    let data = p.window().take_snapshot().unwrap();
    image::save_buffer(
        file,
        data.as_bytes(),
        data.width(),
        data.height(),
        image::ColorType::Rgba8,
    )
    .unwrap();
}
fn tap(p: &Panel, x: f32, y: f32) {
    use slint::platform::{PointerEventButton, WindowEvent};
    let position = slint::LogicalPosition::new(x, y);
    let button = PointerEventButton::Left;
    p.window()
        .dispatch_event(WindowEvent::PointerMoved { position });
    p.window()
        .dispatch_event(WindowEvent::PointerPressed { position, button });
    p.window()
        .dispatch_event(WindowEvent::PointerReleased { position, button });
}
pub fn run(p: Panel, st: Rc<RefCell<State>>) -> Result<(), Box<dyn std::error::Error>> {
    let assistant = ai::Ai::new(&p, &st.borrow().store, std::ptr::null_mut(), true);
    let a = assistant.clone();
    let w = p.as_weak();
    let state = st.clone();
    p.on_action(move |op, n| a.handle(&w.unwrap(), state.clone(), &op, n));
    let w = p.as_weak();
    let idle = smoke::usage();
    Timer::single_shot(Duration::from_secs(3), move || {
        eprintln!("CPU: {} ms / 3000 ms", (smoke::usage() - idle) / 10000);
        let p = w.unwrap();
        p.show().unwrap();
        p.invoke_reset();
        snap(&p, "target/ai-home.png");
        tap(&p, 201., 32.);
        assert_eq!(p.get_ai_page(), 2);
        assert_eq!(p.get_ai_name(), "OpenAI");
        assert!(!p.get_ai_enabled());
        snap(&p, "target/ai-settings.png");
        tap(&p, 435., 109.);
        assert_eq!(p.get_ai_id(), 5);
        p.set_ai_model("fixture".into());
        p.set_ai_base(server().into());
        tap(&p, 440., 35.);
        assert!(p.get_ai_enabled());
        p.set_ai_key("sample-only".into());
        snap(&p, "target/ai-masked.png");
        tap(&p, 228., 530.);
        assert!(p.get_ai_key().is_empty());
        assert_eq!(p.get_ai_page(), 1);
        snap(&p, "target/ai-input.png");
        tap(&p, 165., 100.);
        assert_eq!(p.get_ai_task(), 1);
        p.set_ai_text("OTP: 123456".into());
        p.invoke_action("ai-send".into(), 0);
        assert!(!p.get_ai_busy());
        p.set_ai_text("The update is ready.".into());
        tap(&p, 305., 530.);
        assert!(p.get_ai_busy());
        next(p.as_weak(), 1, 0);
    });
    slint::run_event_loop_until_quit()?;
    Ok(())
}
fn next(w: slint::Weak<Panel>, n: i32, i: u32) {
    Timer::single_shot(Duration::from_millis(50), move || {
        let p = w.unwrap();
        if p.get_ai_busy() {
            assert!(i < 200);
            next(w, n, i + 1);
            return;
        }
        assert_eq!(
            p.get_ai_answer(),
            "Bản cập nhật đã sẵn sàng.",
            "{}",
            p.get_ai_status()
        );
        assert_eq!(p.get_ai_total(), n * 17);
        if n == 1 {
            snap(&p, "target/ai-result.png");
            eprintln!("one request");
            smoke::usage();
        }
        if n < 24 {
            p.invoke_action("ai-send".into(), 0);
            next(w, n + 1, 0);
            return;
        }
        eprintln!("24 requests");
        smoke::usage();
        p.invoke_action("ai-send".into(), 0);
        p.invoke_action("ai-cancel".into(), 0);
        assert!(!p.get_ai_busy() && p.get_ai_answer().is_empty());
        p.invoke_action("ai-settings".into(), 0);
        p.set_ai_base("https://example.org/v1".into());
        p.invoke_action("ai-save".into(), 0);
        assert!(!p.get_ai_has_key());
        p.invoke_clear_ai();
        p.hide().unwrap();
        let idle = smoke::usage();
        Timer::single_shot(Duration::from_secs(3), move || {
            eprintln!(
                "Idle after: {} ms / 3000 ms",
                (smoke::usage() - idle) / 10000
            );
            slint::quit_event_loop().unwrap();
        });
    });
}
