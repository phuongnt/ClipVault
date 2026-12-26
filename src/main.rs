#![windows_subsystem = "windows"]
mod actions;
mod ai;
#[cfg(feature = "preview")]
mod ai_test;
mod native;
mod productivity;
mod smart;
mod store;
mod transport;
use native::*;
use slint::{ComponentHandle, SharedString, Timer};
use std::{cell::RefCell, rc::Rc, time::Duration};
include!("ui.rs");
struct State {
    store: store::Store,
    query: String,
    target: usize,
}
impl State {
    fn refresh(&self, p: &Panel) {
        let groups: std::collections::BTreeSet<_> = self
            .store
            .details
            .values()
            .filter(|d| !d.group.is_empty())
            .map(|d| d.group.clone())
            .collect();
        p.set_groups(
            Rc::new(slint::VecModel::from(
                groups
                    .into_iter()
                    .map(SharedString::from)
                    .collect::<Vec<_>>(),
            ))
            .into(),
        );
        p.set_queued(self.store.queue.len() as i32);
        let query = productivity::fold(&self.query);
        let category = p.get_category();
        let starred = p.get_starred();
        let mut rows: Vec<_> = self
            .store
            .rows
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                category == 0
                    || category
                        == match self.store.media.get(&r.0) {
                            None => 1,
                            Some((15, _)) => 3,
                            _ => 2,
                        }
            })
            .filter(|(_, r)| !starred || r.2)
            .filter(|(_, r)| self.store.matches(r.0, &r.1, &query))
            .map(|(i, r)| {
                let media = self.store.media.get(&r.0);
                let pic = media.is_some_and(|m| m.0 != 15);
                let kind = match media {
                    None => smart::kind(&r.1),
                    Some((15, _)) => "Files",
                    _ => "Image",
                };
                let thumb = if let Some((_, t)) = media
                    && t.len() == 48 * 48 * 4
                {
                    slint::Image::from_rgba8(
                        slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(t, 48, 48),
                    )
                } else {
                    slint::Image::default()
                };
                let mut badge = String::new();
                if let Some(d) = self.store.details.get(&r.0) {
                    if !d.alias.is_empty() {
                        badge.push_str(&format!(";{}   ", d.alias));
                    }
                    if !d.group.is_empty() {
                        badge.push_str(&format!("#{}   ", d.group));
                    }
                    if !d.ocr.is_empty() {
                        badge.push_str("OCR   ");
                    }
                }
                Entry {
                    badge: badge.into(),
                    kind: kind.into(),
                    pic,
                    thumb,
                    pos: self
                        .store
                        .queue
                        .iter()
                        .position(|id| *id == r.0)
                        .map_or(0, |n| n as i32 + 1),
                    idx: i as _,
                    count: r.1.chars().count() as _,
                    pinned: r.2,
                    preview: r
                        .1
                        .chars()
                        .take(150)
                        .collect::<String>()
                        .replace(['\n', '\r', '\t'], " ")
                        .into(),
                }
            })
            .collect();
        rows.sort_by_key(|r| {
            (
                query.starts_with(';')
                    && !self
                        .store
                        .details
                        .get(&self.store.rows[r.idx as usize].0)
                        .is_some_and(|d| format!(";{}", productivity::fold(&d.alias)) == query),
                !r.pinned,
            )
        });
        p.set_selected(p.get_selected().min((rows.len() as i32 - 1).max(0)));
        p.set_items(Rc::new(slint::VecModel::from(rows)).into());
    }
}
fn main() {
    #[cfg(feature = "preview")]
    if std::env::args().any(|s| s == "--fixture" || s == "--smoke") {
        std::panic::set_hook(Box::new(|info| {
            eprintln!("{info}");
            std::process::exit(2)
        }));
        if std::env::args().any(|s| s == "--fixture") {
            return smoke::fixture();
        }
    }
    if let Err(e) = run() {
        alert(&e.to_string())
    }
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let p = Panel::new()?;
    #[cfg(feature = "preview")]
    if std::env::args().any(|s| s == "--preview") {
        return preview::run(p);
    }
    #[cfg(feature = "preview")]
    let demo = std::env::args().any(|s| s == "--demo")
        || std::env::current_exe()?
            .file_stem()
            .is_some_and(|v| v.to_string_lossy().eq_ignore_ascii_case("ClipVault-Demo"));
    #[cfg(not(feature = "preview"))]
    let demo = false;
    let test = cfg!(feature = "preview") && std::env::args().any(|s| s == "--smoke");
    let Some(native) = (unsafe { Native::new(test || demo) }) else {
        return Ok(());
    };
    let h = native.0;
    let db = if test || demo {
        rusqlite::Connection::open_in_memory()?
    } else {
        let dir = std::path::PathBuf::from(
            std::env::var_os("LOCALAPPDATA").ok_or("Missing LocalAppData")?,
        )
        .join("ClipVault");
        std::fs::create_dir_all(&dir)?;
        rusqlite::Connection::open(dir.join("history.db"))?
    };
    let store = store::Store::open(db)?;
    #[cfg(feature = "preview")]
    let store = if demo {
        let mut db = store;
        db.capture("Lịch họp thứ Sáu".to_string().into())?;
        db.label(
            1,
            store::Details {
                group: "Dự án".into(),
                alias: "lich".into(),
                ..Default::default()
            },
        )?;
        db.capture(
            "const project = \"ClipVault\";\nlet total = 42; // sample"
                .to_string()
                .into(),
        )?;
        let dir = std::env::current_exe()?.parent().unwrap().to_owned();
        if let Ok(bytes) = std::fs::read(dir.join("demo.png"))
            && let Some(c) = smart::picture(bytes, true)
        {
            db.capture(c)?;
        }
        db
    } else {
        store
    };
    actions::load(&p, &store);
    let assistant = ai::Ai::new(&p, &store, h, demo || test);
    let state = Rc::new(RefCell::new(State {
        store,
        query: String::new(),
        target: 0,
    }));

    if !test && !demo {
        p.set_automatic(startup(None).unwrap_or(false));
    }
    let closer = assistant.clone();
    let close_p = p.as_weak();
    p.window().on_close_requested(move || {
        closer.close(&close_p.unwrap());
        slint::CloseRequestResponse::HideWindow
    });
    let weak = p.as_weak();
    let st = state.clone();
    p.on_search(move |q: SharedString| {
        let mut s = st.borrow_mut();
        weak.unwrap().set_notice("".into());
        s.query = q.to_string();
        s.refresh(&weak.unwrap());
    });
    let weak = p.as_weak();
    let st = state.clone();
    let ui_ai = assistant.clone();
    p.on_action(move |a, i| {
        let p = weak.unwrap();
        if a.starts_with("ai-") {
            ui_ai.handle(&p, st.clone(), &a, i);
            return;
        }
        if p.get_ai_page() != 0 {
            return;
        }
        if demo && a == "startup" {
            return;
        }
        let mut s = st.borrow_mut();
        if a == "ocr" {
            drop(s);
            productivity::scan(&p, st.clone());
            return;
        }
        s.action(&p, h, &a, i);
    });

    let weak = p.as_weak();

    let state_initial = state.clone();
    HANDLER.with(|slot| {
        *slot.borrow_mut() = Some(Box::new(move |cmd, v, n| {
            let p = weak.unwrap();
            {
                match cmd {
                    0 => (),
                    20..=24 => {
                        if !own_window(v) {
                            assistant.anywhere(&p, state.clone(), v, cmd);
                        }
                        return;
                    }
                    6 | 7 => {
                        let mut s = state.borrow_mut();
                        s.store.finish_paste(cmd == 6);
                        if p.window().is_visible() {
                            s.refresh(&p)
                        }
                        return;
                    }
                    3..=5 => {
                        if p.get_ai_page() != 0 {
                            return;
                        }
                        let mut s = state.borrow_mut();
                        if !own_window(v) {
                            s.target = v;
                        }
                        let op = match cmd {
                            3 => "next",
                            4 => "latest",
                            _ => "collect",
                        };
                        if !p.get_paused() || cmd == 3 {
                            let collecting = p.get_collecting();
                            s.action(&p, h, op, 0);
                            if !p.get_notice().is_empty() {
                                unsafe { notify(h, &p.get_notice()) };
                            } else if cmd == 5 {
                                unsafe {
                                    notify(
                                        h,
                                        match (collecting, p.get_vi()) {
                                            (false, true) => {
                                                "Đang gom văn bản. Alt + Shift + C để gộp."
                                            }
                                            (false, false) => {
                                                "Collecting text. Alt + Shift + C to merge."
                                            }
                                            (true, true) => "Đã gộp vào clipboard.",
                                            _ => "Merged into clipboard.",
                                        },
                                    )
                                };
                            }
                        }
                        return;
                    }
                    1 => {
                        assistant.close(&p);
                        if p.window().is_visible() && own_window(v) {
                            let _ = p.hide();
                        } else {
                            let mut s = state.borrow_mut();
                            s.target = if own_window(v) { 0 } else { v };
                            s.query.clear();
                            s.store.current = None;
                            p.set_starred(false);
                            p.set_category(0);
                            p.set_notice("".into());
                            s.refresh(&p);
                            drop(s);
                            p.set_can_paste(v != 0 && !own_window(v));
                            #[cfg(feature = "preview")]
                            let now = std::time::Instant::now();
                            let _ = p.show();
                            p.invoke_reset();
                            unsafe { focus(&p, v) };
                            #[cfg(feature = "preview")]
                            if test {
                                eprintln!("show + focus: {:?}", now.elapsed());
                            }
                        }
                    }
                    _ => {
                        let _ = slint::quit_event_loop();
                    }
                }
            }
            if cmd == 0 && !demo {
                #[cfg(feature = "preview")]
                if test && !smoke::fixture_owner() {
                    return;
                }
                if assistant.skip(v, &p) {
                    return;
                }
                let seq = v;
                if !p.get_paused() {
                    match unsafe { read(h, seq, p.get_images(), p.get_files()) } {
                        Ok(Some(text)) => {
                            if ai::secret_clip(&text.text) {
                                return;
                            }
                            let mut s = state.borrow_mut();
                            if let Err(e) = s.store.incoming(text) {
                                p.set_paused(true);
                                alert(&e.to_string())
                            } else {
                                if p.get_collecting()
                                    && let Some(r) = s.store.rows.first()
                                {
                                    let id = r.0;
                                    if !s.store.media.contains_key(&id) && s.store.queue.len() < 500
                                    {
                                        s.store.queue.push(id);
                                    }
                                }
                                if p.window().is_visible() && p.get_ai_page() == 0 {
                                    s.refresh(&p)
                                }
                            }
                        }
                        Err(_) if n > 0 => {
                            Timer::single_shot(Duration::from_millis(30), move || {
                                dispatch(0, seq, n - 1)
                            })
                        }
                        _ => {}
                    }
                }
            }
        }))
    });
    #[cfg(feature = "preview")]
    if test {
        smoke::start(&p, h, state_initial.clone());
    }
    if !test && !std::env::args().any(|s| s == "--hidden") {
        state_initial.borrow().refresh(&p);
        p.show()?;
        unsafe { focus(&p, 0) };
        p.invoke_reset();
    }
    if demo {
        p.window().on_close_requested(|| {
            let _ = slint::quit_event_loop();
            slint::CloseRequestResponse::HideWindow
        });
        Timer::single_shot(Duration::from_secs(240), || {
            let _ = slint::quit_event_loop();
        });
    }
    slint::run_event_loop_until_quit()?;
    HANDLER.with(|slot| slot.borrow_mut().take());
    drop(native);
    Ok(())
}
#[test]
fn popup_search() {
    use slint::Model;
    let p = Panel::new().unwrap();
    let mut store = store::Store::open(rusqlite::Connection::open_in_memory().unwrap()).unwrap();
    store.add("Tiếng Việt".into()).unwrap();
    store.add("English".into()).unwrap();
    let state = State {
        store,
        query: "việt".into(),
        target: 0,
    };
    state.refresh(&p);
    assert_eq!(p.get_items().row_count(), 1);
    assert_eq!(p.get_items().row_data(0).unwrap().preview, "Tiếng Việt");
    p.set_starred(true);
    state.refresh(&p);
    assert_eq!(p.get_items().row_count(), 0);
    let mut state = state;
    state.store.edit(1, "pin").unwrap();
    state.refresh(&p);
    assert_eq!(p.get_items().row_count(), 1);
    assert_eq!(p.get_items().row_data(0).unwrap().idx, 1);
}

#[cfg(feature = "preview")]
mod preview;

#[cfg(feature = "preview")]
mod smoke;
