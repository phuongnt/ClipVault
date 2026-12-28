#![allow(unsafe_op_in_unsafe_fn)]
use std::{
    cell::RefCell,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    System::{DataExchange::*, LibraryLoader::*, Memory::*, Threading::*},
    UI::{Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
};
use windows_sys::w;
type Handler = Box<dyn Fn(usize, usize, u8)>;
thread_local! {pub static HANDLER:RefCell<Option<Handler>> = const{RefCell::new(None)};}
fn emit(code: usize, value: usize) {
    let _ = slint::invoke_from_event_loop(move || dispatch(code, value, 5));
}
pub fn dispatch(code: usize, value: usize, n: u8) {
    HANDLER.with(|q| {
        if let Some(cb) = q.borrow().as_ref() {
            cb(code, value, n)
        }
    });
}
pub fn alert(s: &str) {
    unsafe {
        MessageBoxW(
            null_mut(),
            wide(s).as_ptr(),
            w!("ClipVault"),
            MB_ICONWARNING,
        );
    }
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
unsafe extern "system" fn proc(h: HWND, m: u32, a: usize, b: isize) -> isize {
    match m {
        WM_CLIPBOARDUPDATE => emit(0, GetClipboardSequenceNumber() as _),
        WM_HOTKEY => emit(a, GetForegroundWindow() as _),
        WM_APP if b == WM_LBUTTONUP as isize => emit(1, 0),
        WM_APP if b == WM_RBUTTONUP as isize => {
            let menu = CreatePopupMenu();
            AppendMenuW(menu, MF_STRING, 1, w!("Open ClipVault"));
            AppendMenuW(menu, MF_STRING, 2, w!("Exit"));
            let mut pt = POINT::default();
            GetCursorPos(&mut pt);
            SetForegroundWindow(h);
            let cmd = TrackPopupMenu(menu, TPM_RETURNCMD, pt.x, pt.y, 0, h, null());
            DestroyMenu(menu);
            if cmd > 0 {
                emit(cmd as _, 0);
            }
        }
        _ => return DefWindowProcW(h, m, a, b),
    }
    0
}
pub struct Native(pub HWND, NOTIFYICONDATAW);
impl Native {
    pub unsafe fn new(test: bool) -> Option<Self> {
        let name = if test {
            w!("ClipVault.Test.Listener")
        } else {
            w!("ClipVault.Listener.01")
        };
        if !FindWindowW(name, null()).is_null() {
            alert("ClipVault is already running.");
            return None;
        }
        let instance = GetModuleHandleW(null());
        let class = WNDCLASSW {
            hInstance: instance,
            lpszClassName: name,
            lpfnWndProc: Some(proc),
            ..Default::default()
        };
        RegisterClassW(&class);
        let h = CreateWindowExW(
            0,
            name,
            name,
            0,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if h.is_null() || AddClipboardFormatListener(h) == 0 {
            alert("Clipboard listener unavailable");
            return None;
        }
        let mut icon = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as _,
            hWnd: h,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: WM_APP,
            hIcon: LoadIconW(instance, 101usize as _),
            ..Default::default()
        };
        let tip = wide("ClipVault · Alt + V");
        icon.szTip[..tip.len()].copy_from_slice(&tip);
        if Shell_NotifyIconW(NIM_ADD, &icon) == 0 {
            alert("Tray unavailable");
            return None;
        }
        if RegisterHotKey(h, 1, MOD_ALT | MOD_NOREPEAT, 86) == 0 {
            if test {
                assert_ne!(
                    RegisterHotKey(h, 1, MOD_ALT | MOD_SHIFT | MOD_NOREPEAT, VK_F10 as u32),
                    0
                );
                eprintln!("Alt+V occupied; registered alternate test shortcut");
                return Some(Self(h, icon));
            }
            alert("Alt+V unavailable. Open ClipVault from the tray.")
        }
        if !test {
            for (id, mods, key, label) in [
                (3, MOD_CONTROL | MOD_ALT, 86, "Ctrl+Alt+V"),
                (4, MOD_ALT | MOD_SHIFT, 86, "Alt+Shift+V"),
                (5, MOD_ALT | MOD_SHIFT, 67, "Alt+Shift+C"),
            ] {
                if RegisterHotKey(h, id, mods | MOD_NOREPEAT, key) == 0 {
                    alert(&format!("{label} unavailable"));
                }
            }
        }
        Some(Self(h, icon))
    }
}
impl Drop for Native {
    fn drop(&mut self) {
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &self.1);
            for id in [1, 3, 4, 5] {
                UnregisterHotKey(self.0, id);
            }
            for id in 20..25 {
                UnregisterHotKey(self.0, id);
            }
            RemoveClipboardFormatListener(self.0);
            DestroyWindow(self.0);
        }
    }
}
unsafe fn excluded(owner: HWND) -> bool {
    let mut pid = 0;
    GetWindowThreadProcessId(owner, &mut pid);
    let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
    if p.is_null() {
        return true;
    }
    let mut buf = [0u16; 1024];
    let mut len = 1024;
    let ok = QueryFullProcessImageNameW(p, 0, buf.as_mut_ptr(), &mut len);
    CloseHandle(p);
    if ok == 0 {
        return true;
    }
    let path = String::from_utf16_lossy(&buf[..len as usize]).to_lowercase();
    matches!(
        path.rsplit('\\').next().unwrap(),
        "keepass.exe" | "keepassxc.exe" | "1password.exe" | "bitwarden.exe" | "protonpass.exe"
    )
}
struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        unsafe {
            CloseClipboard();
        }
    }
}
// Other clipboard viewers may briefly hold the global Windows clipboard lock.
unsafe fn open_briefly(h: HWND) -> bool {
    for delay in [0, 2, 5, 10, 15] {
        if delay != 0 {
            std::thread::sleep(std::time::Duration::from_millis(delay))
        }
        if OpenClipboard(h) != 0 {
            return true;
        }
    }
    false
}
pub unsafe fn read(
    h: HWND,
    seq: usize,
    images: bool,
    files: bool,
) -> Result<Option<crate::smart::Clip>, ()> {
    if !open_briefly(h) {
        return Err(());
    }
    let _guard = Guard;
    let owner = GetClipboardOwner();
    if owner == h || GetClipboardSequenceNumber() as usize != seq || excluded(owner) {
        return Ok(None);
    }
    for name in [
        "ExcludeClipboardContentFromMonitorProcessing",
        "CanIncludeInClipboardHistory",
        "Clipboard Viewer Ignore",
    ] {
        if IsClipboardFormatAvailable(RegisterClipboardFormatW(wide(name).as_ptr())) != 0 {
            return Ok(None);
        }
    }
    if IsClipboardFormatAvailable(15) != 0 {
        if !files {
            return Ok(None);
        }
        let handle = GetClipboardData(15);
        if handle.is_null() {
            return Err(());
        }
        let n = DragQueryFileW(handle, u32::MAX, null_mut(), 0);
        if n > 512 {
            return Ok(None);
        }
        let mut names = vec![];
        let mut total = 0;
        for i in 0..n {
            let len = DragQueryFileW(handle, i, null_mut(), 0);
            if len == 0 || len > 32767 {
                return Ok(None);
            }
            total += len;
            if total > 262144 {
                return Ok(None);
            }
            let mut buf = vec![0u16; len as usize + 1];
            if DragQueryFileW(handle, i, buf.as_mut_ptr(), len + 1) != len {
                return Err(());
            }
            let Ok(name) = String::from_utf16(&buf[..len as usize]) else {
                return Ok(None);
            };
            names.push(name);
        }
        return Ok(crate::smart::files(&names));
    }
    if IsClipboardFormatAvailable(13) == 0 {
        if !images {
            return Ok(None);
        }
        for fmt in [8, RegisterClipboardFormatW(w!("PNG"))] {
            if fmt == 0 || IsClipboardFormatAvailable(fmt) == 0 {
                continue;
            }
            let mem = GetClipboardData(fmt);
            if mem.is_null() {
                continue;
            }
            let size = GlobalSize(mem);
            if size == 0 || size > 16 * 1024 * 1024 {
                continue;
            }
            let ptr = GlobalLock(mem);
            if ptr.is_null() {
                continue;
            }
            let bytes = std::slice::from_raw_parts(ptr.cast::<u8>(), size).to_vec();
            GlobalUnlock(mem);
            drop(_guard);
            return Ok(crate::smart::picture(bytes, fmt != 8));
        }
        return Ok(None);
    }
    let mem = GetClipboardData(13);
    let n = GlobalSize(mem) / 2;
    if n == 0 || n > 32769 {
        return Ok(None);
    }
    let ptr = GlobalLock(mem) as *const u16;
    if ptr.is_null() {
        return Ok(None);
    }
    let slice = std::slice::from_raw_parts(ptr, n);
    let s = String::from_utf16_lossy(&slice[..slice.iter().position(|x| *x == 0).unwrap_or(n)]);
    GlobalUnlock(mem);
    Ok((!s.trim().is_empty()).then(|| s.into()))
}
pub unsafe fn copy(h: HWND, s: &str) -> bool {
    let data = wide(s);
    copy_bytes(
        h,
        13,
        std::slice::from_raw_parts(data.as_ptr().cast(), data.len() * 2),
    )
}
pub unsafe fn copy_bytes(h: HWND, fmt: u32, data: &[u8]) -> bool {
    let fmt = if fmt == 1 {
        RegisterClipboardFormatW(w!("PNG"))
    } else {
        fmt
    };
    if fmt == 0 || data.is_empty() || !open_briefly(h) {
        return false;
    }
    let _guard = Guard;
    let mem = GlobalAlloc(GMEM_MOVEABLE, data.len());
    if mem.is_null() {
        return false;
    }
    let ptr = GlobalLock(mem);
    if ptr.is_null() {
        GlobalFree(mem);
        return false;
    }
    std::ptr::copy_nonoverlapping(data.as_ptr(), ptr.cast(), data.len());
    GlobalUnlock(mem);
    if EmptyClipboard() == 0 || SetClipboardData(fmt, mem).is_null() {
        GlobalFree(mem);
        return false;
    }
    true
}
pub fn own_window(v: usize) -> bool {
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(v as HWND, &mut pid);
    }
    pid == std::process::id()
}
unsafe fn paste_hint(h: HWND, vi: bool) {
    notify(
        h,
        if vi {
            "Đã sao chép. Nhấn Ctrl + V để dán."
        } else {
            "Copied. Press Ctrl + V to paste."
        },
    );
}
pub unsafe fn notify(h: HWND, message: &str) {
    let mut note = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as _,
        hWnd: h,
        uID: 1,
        uFlags: NIF_INFO,
        dwInfoFlags: NIIF_INFO,
        ..Default::default()
    };
    let title = wide("ClipVault");
    let msg = wide(message);
    note.szInfoTitle[..title.len()].copy_from_slice(&title);
    let len = msg.len().min(255);
    note.szInfo[..len].copy_from_slice(&msg[..len]);
    Shell_NotifyIconW(NIM_MODIFY, &note);
}
pub unsafe fn paste(target: usize, listener: HWND, vi: bool, queued: bool) {
    let seq = GetClipboardSequenceNumber();
    let h = target as HWND;
    if h.is_null() {
        return;
    }
    if IsWindow(h) == 0 {
        paste_hint(listener, vi);
        if queued {
            emit(7, 0);
        }
        return;
    }
    SetForegroundWindow(h);
    try_paste(target, listener, vi, seq, queued, 24)
}
unsafe fn try_paste(target: usize, listener: HWND, vi: bool, seq: u32, queued: bool, retries: u8) {
    slint::Timer::single_shot(
        std::time::Duration::from_millis(if retries == 24 { 75 } else { 35 }),
        move || {
            let finish = |ok: bool| {
                if queued {
                    emit(if ok { 6 } else { 7 }, 0);
                }
            };
            if GetClipboardSequenceNumber() != seq {
                finish(false);
                return;
            }
            if GetForegroundWindow() as usize != target {
                finish(false);
                paste_hint(listener, vi);
                return;
            }
            if [VK_MENU, VK_SHIFT, VK_CONTROL, VK_LWIN, VK_RWIN]
                .iter()
                .any(|k| GetAsyncKeyState(*k as i32) < 0)
            {
                if retries > 0 {
                    try_paste(target, listener, vi, seq, queued, retries - 1);
                } else {
                    finish(false);
                    paste_hint(listener, vi);
                }
                return;
            }
            let mut keys = [INPUT::default(); 4];
            for (i, key) in keys.iter_mut().enumerate() {
                key.r#type = INPUT_KEYBOARD;
                key.Anonymous.ki = KEYBDINPUT {
                    wVk: if i == 0 || i == 3 { VK_CONTROL } else { 86 },
                    dwFlags: if i >= 2 { KEYEVENTF_KEYUP } else { 0 },
                    ..Default::default()
                };
            }
            let ok = SendInput(4, keys.as_ptr(), size_of::<INPUT>() as _) == 4;
            finish(ok);
            if !ok {
                paste_hint(listener, vi);
            }
        },
    );
}
pub fn startup(enable: Option<bool>) -> std::io::Result<bool> {
    use windows::ApplicationModel::{Package, StartupTask, StartupTaskState as State};
    if Package::Current().is_ok() {
        let change = || -> windows::core::Result<bool> {
            let task = StartupTask::GetAsync(windows::core::h!("ClipVaultStartup"))?.join()?;
            let state = match enable {
                Some(true) => task.RequestEnableAsync()?.join()?,
                Some(false) => {
                    task.Disable()?;
                    task.State()?
                }
                None => task.State()?,
            };
            Ok(matches!(state, State::Enabled | State::EnabledByPolicy))
        };
        let active = change().map_err(|e| std::io::Error::other(e.to_string()))?;
        if enable.is_some_and(|requested| requested != active) {
            return Err(std::io::Error::other(
                "Check Windows Settings > Apps > Startup or administrator policy.",
            ));
        }
        return Ok(active);
    }
    use winreg::{RegKey, enums::*};
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER)
        .create_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Run")?;
    match enable {
        Some(true) => key.set_value(
            "ClipVault",
            &format!("\"{}\" --hidden", std::env::current_exe()?.display()),
        )?,
        Some(false) => key.delete_value("ClipVault")?,
        None => {}
    }
    Ok(key.get_value::<String, _>("ClipVault").is_ok())
}

fn centered(start: i32, end: i32, size: i32) -> i32 {
    start + ((end - start - size) / 2).max(0)
}
pub unsafe fn focus(panel: &crate::Panel, target: usize) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use slint::ComponentHandle;
    use windows_sys::Win32::Graphics::Gdi::*;
    let handle = panel.window().window_handle();
    let Ok(raw) = handle.window_handle() else {
        return;
    };
    let RawWindowHandle::Win32(win) = raw.as_raw() else {
        return;
    };
    let hwnd = win.hwnd.get() as HWND;
    if IsIconic(hwnd) != 0 {
        ShowWindow(hwnd, SW_RESTORE);
    }
    for kind in [ICON_BIG, ICON_SMALL] {
        SendMessageW(
            hwnd,
            WM_SETICON,
            kind as _,
            LoadIconW(GetModuleHandleW(null()), 101usize as _) as _,
        );
    }
    let mut pt = POINT::default();
    GetCursorPos(&mut pt);
    let mon = if target == 0 {
        MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST)
    } else {
        MonitorFromWindow(target as HWND, MONITOR_DEFAULTTONEAREST)
    };
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as _,
        ..Default::default()
    };
    if GetMonitorInfoW(mon, &mut info) != 0 {
        let r = info.rcWork;
        for _ in 0..2 {
            let scale = panel.window().scale_factor();
            panel.set_panel_height((((r.bottom - r.top - 60) as f32) / scale).clamp(300., 564.));
            panel
                .window()
                .set_size(slint::LogicalSize::new(520., panel.get_panel_height()));
            let mut b = RECT::default();
            GetWindowRect(hwnd, &mut b);
            SetWindowPos(
                hwnd,
                null_mut(),
                centered(r.left, r.right, b.right - b.left),
                centered(r.top, r.bottom, b.bottom - b.top),
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
    SetForegroundWindow(hwnd);
}
#[test]
fn placement() {
    assert_eq!(centered(-1920, 0, 520), -1220);
    assert_eq!(centered(1920, 3840, 780), 2490);
    assert_eq!(centered(10, 490, 520), 10);
}
pub fn ai_keys(h: HWND, keys: &str, enable: bool) -> bool {
    unsafe {
        for id in 20..25 {
            UnregisterHotKey(h, id);
        }
        if !enable {
            return true;
        }
        for (i, key) in keys.bytes().enumerate() {
            if key == b'-' {
                continue;
            }
            let vk = if key == b'_' {
                VK_SPACE as u32
            } else {
                key as u32
            };
            if RegisterHotKey(h, 20 + i as i32, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, vk) == 0 {
                for id in 20..25 {
                    UnregisterHotKey(h, id);
                }
                return false;
            }
        }
        true
    }
}
pub fn key_ready(target: usize) -> bool {
    unsafe {
        target != 0
            && GetForegroundWindow() as usize == target
            && !own_window(target)
            && !excluded(target as HWND)
            && {
                let mut name = [0u16; 128];
                let len = GetClassNameW(target as HWND, name.as_mut_ptr(), 128);
                !matches!(
                    String::from_utf16_lossy(&name[..len as usize]).as_str(),
                    "ConsoleWindowClass" | "CASCADIA_HOSTING_WINDOW_CLASS"
                )
            }
            && [VK_MENU, VK_SHIFT, VK_CONTROL, VK_LWIN, VK_RWIN]
                .iter()
                .all(|k| GetAsyncKeyState(*k as i32) >= 0)
    }
}
pub fn copy_selection(target: usize) -> bool {
    if !key_ready(target) {
        return false;
    }
    unsafe {
        let mut keys = [INPUT::default(); 4];
        for (i, key) in keys.iter_mut().enumerate() {
            key.r#type = INPUT_KEYBOARD;
            key.Anonymous.ki = KEYBDINPUT {
                wVk: if i == 0 || i == 3 { VK_CONTROL } else { 67 },
                dwFlags: if i >= 2 { KEYEVENTF_KEYUP } else { 0 },
                ..Default::default()
            };
        }
        SendInput(4, keys.as_ptr(), size_of::<INPUT>() as _) == 4
    }
}
