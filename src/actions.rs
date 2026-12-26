use super::*;
use windows_sys::Win32::{Foundation::HWND, System::DataExchange::GetClipboardSequenceNumber};
pub fn load(p: &Panel, s: &store::Store) {
    p.set_auto_clean(s.option("auto_clean", 0) == 1);
    p.set_auto_group(s.option("auto_group", 0) == 1);
    p.set_auto_json(s.option("auto_json", 0) == 1);
    let lang = s.option("ocr-lang", 0).clamp(0, 2);
    p.set_lang_index(if productivity::supported(lang) {
        lang
    } else {
        0
    });
    p.set_vi(s.option("lang", 1) != 0);
    p.set_images(s.option("images", 1) != 0);
    p.set_files(s.option("files", 1) != 0);
    p.set_reverse(s.option("reverse", 0) != 0);
    p.set_separator(s.option("separator", 0).clamp(0, 3));
}
impl State {
    pub fn action(&mut self, p: &Panel, h: HWND, op: &str, i: i32) {
        p.set_notice("".into());
        let id = self.store.rows.get(i as usize).map(|r| r.0);
        let err = |vi: &str, en: &str| p.set_notice(if p.get_vi() { vi } else { en }.into());
        if self.store.pending.is_some() && op == "next" {
            return;
        }
        match op {
            "dismiss" => {
                self.store.current = None;
                return;
            }
            "detail" => {
                if let Some(id) = id {
                    productivity::show(p, &mut self.store, id);
                    return;
                }
            }
            "auto_clean" | "auto_json" | "auto_group" | "ocr-lang" => {
                let n = if op == "ocr-lang" {
                    let mut lang = (p.get_lang_index() + 1) % 3;
                    while !productivity::supported(lang) {
                        lang = (lang + 1) % 3;
                    }
                    lang
                } else {
                    1 - self.store.option(op, 0)
                };
                if let Err(e) = self.store.save(op, n) {
                    alert(&e.to_string())
                }
                load(p, &self.store);
            }
            "save-tags" | "export" | "ocr-copy" | "folder" => {
                let Some(id) = self.store.current else { return };
                match op {
                    "save-tags" => match productivity::save(p, &mut self.store, id) {
                        Ok(()) => err("Đã lưu", "Saved"),
                        Err(e) => p.set_notice(e.into()),
                    },
                    "ocr-copy" => {
                        let text = p.get_extracted();
                        if !text.is_empty() && unsafe { copy(h, &text) } {
                            err("Đã sao chép", "Copied")
                        } else {
                            err("Chưa sao chép được", "Nothing copied")
                        }
                    }
                    "folder" => {
                        if let Ok(dir) = productivity::directory() {
                            let _ = std::fs::create_dir_all(&dir);
                            let _ = std::process::Command::new("explorer.exe").arg(dir).spawn();
                        }
                    }
                    _ => match productivity::directory()
                        .and_then(|dir| productivity::export(&self.store, id, &dir))
                    {
                        Ok(path) => {
                            if let Some(f) = smart::files(&[path.display().to_string()])
                                && unsafe { copy_bytes(h, 15, &f.bytes) }
                            {
                                err(
                                    "Đã tạo tệp. Ctrl + V để dán vào thư mục.",
                                    "File ready. Press Ctrl + V in a folder.",
                                );
                            } else {
                                err("Đã lưu, clipboard bận", "Saved, clipboard busy")
                            }
                        }
                        Err(e) => p.set_notice(e.to_string().into()),
                    },
                }
            }
            "hide" => {
                let _ = p.hide();
                return;
            }
            "startup" => match startup(Some(!p.get_automatic())) {
                Ok(v) => p.set_automatic(v),
                Err(e) => alert(&e.to_string()),
            },
            "lang" | "images" | "files" | "reverse" | "separator" => {
                let v = match op {
                    "lang" => !p.get_vi() as i32,
                    "images" => !p.get_images() as i32,
                    "files" => !p.get_files() as i32,
                    "reverse" => !p.get_reverse() as i32,
                    _ => (p.get_separator() + 1) % 4,
                };
                if let Err(e) = self.store.save(op, v) {
                    alert(&e.to_string())
                }
                load(p, &self.store);
            }
            "delete" | "pin" | "clear" => {
                if let Err(e) = self.store.edit(id.unwrap_or(0), op) {
                    alert(&e.to_string())
                }
            }
            "queue" => {
                if let Some(id) = id {
                    if let Some(n) = self.store.queue.iter().position(|v| *v == id) {
                        self.store.queue.remove(n);
                    } else {
                        self.store.queue.push(id);
                    }
                }
            }
            "reset" => {
                self.store.queue.clear();
                p.set_collecting(false);
            }
            "collect" if !p.get_collecting() => {
                p.set_collecting(true);
            }
            _ => {
                let mut op = op;
                if op == "collect" {
                    p.set_collecting(false);
                    op = "merge";
                }
                let reverse = p.get_reverse();
                let q = &self.store.queue;
                let mut text = String::new();
                let mut media = None;
                let index = if reverse {
                    q.len().saturating_sub(1)
                } else {
                    0
                };
                if op == "merge" {
                    let mut parts = vec![];
                    for key in q {
                        if self.store.media.contains_key(key) {
                            err("Chỉ gộp được văn bản", "Only text can be merged");
                            return;
                        }
                        if let Some(r) = self.store.rows.iter().find(|r| r.0 == *key) {
                            parts.push(r.1.as_str());
                        }
                    }
                    if parts.is_empty() {
                        err("Nhấn + để chọn văn bản", "Select text with +");
                        return;
                    }
                    text = smart::join(&parts, p.get_separator());
                } else if op == "latest" {
                    let Ok(Some(clip)) = (unsafe {
                        read(
                            std::ptr::null_mut(),
                            GetClipboardSequenceNumber() as _,
                            false,
                            false,
                        )
                    }) else {
                        return;
                    };
                    text = clip.text;
                } else {
                    let key = if op == "next" {
                        q.get(index).copied()
                    } else {
                        id
                    };
                    let Some(row) = self.store.rows.iter().find(|r| Some(r.0) == key) else {
                        err("Nhấn + để thêm vào hàng đợi", "Use + to queue clips");
                        return;
                    };
                    if let Some((fmt, _)) = self.store.media.get(&row.0)
                        && op != "plain"
                    {
                        if op != "paste" && op != "next" {
                            err("Chọn một mục văn bản", "Select a text clip");
                            return;
                        }
                        let Ok(bytes) = self.store.payload(row.0) else {
                            err("Không đọc được dữ liệu", "Cannot read clip");
                            return;
                        };
                        media = Some((*fmt, bytes));
                    } else if op == "paste" || op == "next" {
                        text = if op == "paste"
                            && self.query.starts_with(';')
                            && self
                                .store
                                .details
                                .get(&row.0)
                                .is_some_and(|d| !d.alias.is_empty())
                        {
                            productivity::expand(&row.1)
                        } else {
                            row.1.clone()
                        };
                    } else {
                        if self.store.media.get(&row.0).is_some_and(|m| m.0 != 15) {
                            err("Ảnh không có văn bản", "Image has no plain text");
                            return;
                        }
                        let Some(value) = smart::transform(&row.1, op) else {
                            err(
                                "Nội dung không phù hợp với thao tác",
                                "Incompatible content",
                            );
                            return;
                        };
                        text = value;
                    }
                }
                if media.is_none() && (text.is_empty() || text.contains('\0')) {
                    err("Văn bản không hợp lệ", "Invalid text");
                    return;
                }
                let ok = unsafe {
                    if let Some((fmt, bytes)) = media {
                        copy_bytes(h, fmt, &bytes)
                    } else {
                        copy(h, &text)
                    }
                };
                if !ok {
                    err("Clipboard đang bận", "Clipboard busy");
                    return;
                }
                if op == "next" {
                    if self.target == 0 {
                        self.store.queue.remove(index);
                    } else {
                        self.store.pending = Some((index, self.store.queue[index]));
                    }
                }
                if op == "merge" {
                    self.store.queue.clear();
                    p.set_collecting(false);
                }
                let _ = p.hide();
                if op != "merge" {
                    unsafe { paste(self.target, h, p.get_vi(), op == "next") }
                }
                return;
            }
        }
        self.refresh(p)
    }
}
