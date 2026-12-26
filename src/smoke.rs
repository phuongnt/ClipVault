//! Windows integration fixture. Only used in builds with the preview feature.
use super::*;
use std::{
    ptr::null_mut,
    sync::atomic::{AtomicU32, Ordering},
    time::Instant,
};
use windows_sys::{
    Win32::{
        Foundation::*,
        System::{DataExchange::*, ProcessStatus::*, Threading::*},
        UI::WindowsAndMessaging::*,
    },
    w,
};
static PID: AtomicU32 = AtomicU32::new(0);
const SAMPLE: &str = "ClipVault thử nghiệm · Tiếng Việt 123";
pub fn fixture_owner() -> bool {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(GetClipboardOwner(), &mut pid);
        pid != 0 && pid == PID.load(Ordering::Relaxed)
    }
}
pub fn fixture() {
    unsafe {
        let h = CreateWindowExW(
            0,
            w!("EDIT"),
            w!(""),
            WS_VISIBLE | WS_OVERLAPPEDWINDOW | 0x80,
            450,
            300,
            510,
            105,
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
        );
        assert!(!h.is_null());
        std::thread::sleep(Duration::from_millis(120));
        eprintln!("fixture focus={}", SetForegroundWindow(h));

        assert!(copy(h, SAMPLE));
        let start = Instant::now();
        loop {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            if GetForegroundWindow() == h {
                AllowSetForegroundWindow(std::env::args().nth(2).unwrap().parse().unwrap());
            }
            let mut data = [0u16; 100];
            let len = GetWindowTextW(h, data.as_mut_ptr(), 100);
            if len > 0 {
                assert_eq!(String::from_utf16_lossy(&data[..len as usize]), SAMPLE);
                DestroyWindow(h);
                return;
            }
            if start.elapsed().as_secs() > 65 {
                std::process::exit(3)
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}
pub fn usage() -> u64 {
    unsafe {
        let mut m = PROCESS_MEMORY_COUNTERS::default();
        let p = GetCurrentProcess();
        assert_ne!(
            GetProcessMemoryInfo(p, &mut m, size_of::<PROCESS_MEMORY_COUNTERS>() as u32),
            0
        );
        eprintln!("working set {:.2} MiB", m.WorkingSetSize as f64 / 1048576.);
        let mut a = FILETIME::default();
        let mut b = a;
        let mut k = a;
        let mut u = a;
        GetProcessTimes(p, &mut a, &mut b, &mut k, &mut u);
        k.dwLowDateTime as u64 + u.dwLowDateTime as u64
    }
}
pub fn start(p: &Panel, h: HWND, st: Rc<RefCell<State>>) {
    let weak = p.as_weak();
    let cpu = usage();
    Timer::single_shot(Duration::from_secs(4), move || unsafe {
        eprintln!("idle CPU time {} ms / 4 s", (usage() - cpu) / 10000);
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .arg("--fixture")
            .arg(std::process::id().to_string())
            .spawn()
            .unwrap();
        eprintln!("grant={}", AllowSetForegroundWindow(child.id()));
        PID.store(child.id(), Ordering::Relaxed);
        Timer::single_shot(Duration::from_millis(550), move || {
            assert_eq!(
                st.borrow().store.rows.first().map(|r| r.1.as_str()),
                Some(SAMPLE),
                "clipboard listener"
            );
            let target = GetClipboardOwner();
            assert!(fixture_owner());
            let deadline = Instant::now();
            while target != GetForegroundWindow() && deadline.elapsed().as_secs() < 60 {
                std::thread::sleep(Duration::from_millis(30));
            }
            assert_eq!(target, GetForegroundWindow(), "fixture not focused");
            assert!(fixture_owner());
            let now = Instant::now();
            SendMessageW(h, WM_HOTKEY, 1, 0);
            Timer::single_shot(Duration::from_millis(350), move || {
                let p = weak.unwrap();
                assert!(p.window().is_visible());
                assert_eq!(st.borrow().target, target as usize);
                assert!(own_window(GetForegroundWindow() as usize));
                eprintln!("popup visible at {:?} check", now.elapsed());
                usage();
                p.invoke_action("paste".into(), 0);
                Timer::single_shot(Duration::from_millis(750), move || {
                    let result = child.wait().unwrap();
                    assert!(result.success(), "paste failed {result}");
                    eprintln!(
                        "PASS: clipboard listener, foreground, hotkey handler, paste to separate Win32 EDIT, Unicode"
                    );
                    assert!(!p.window().is_visible());
                    SendMessageW(h, WM_APP, 0, WM_LBUTTONUP as _);
                    Timer::single_shot(Duration::from_millis(300), move || {
                        assert!(p.window().is_visible() && !p.get_can_paste());
                        eprintln!("PASS: tray handler");
                        slint::quit_event_loop().unwrap();
                    });
                });
            });
        });
    });
}
