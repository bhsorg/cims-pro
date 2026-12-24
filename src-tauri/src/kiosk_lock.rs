use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use tauri::Manager;

static KIOSK_LOCKED: AtomicBool = AtomicBool::new(false);
static TASKMGR_LOCKED: AtomicBool = AtomicBool::new(false);
static ALLOW_EXIT: AtomicBool = AtomicBool::new(false);
static HOOK_THREAD_ID: AtomicU32 = AtomicU32::new(0);
static TIMER_STRIP_ACTIVE: AtomicBool = AtomicBool::new(false);
static TIMER_KEEPER_RUNNING: AtomicBool = AtomicBool::new(false);

pub fn is_exit_allowed() -> bool {
    ALLOW_EXIT.load(Ordering::SeqCst)
}

pub fn authorize_exit() {
    ALLOW_EXIT.store(true, Ordering::SeqCst);
    KIOSK_LOCKED.store(false, Ordering::SeqCst);
    TASKMGR_LOCKED.store(false, Ordering::SeqCst);
    TIMER_STRIP_ACTIVE.store(false, Ordering::SeqCst);
    win_hook::stop_hook();
    set_taskbar_visible(true);
    set_task_manager_disabled(false);
}

#[cfg(target_os = "windows")]
mod win_hook {
    use super::{HOOK_THREAD_ID, KIOSK_LOCKED, TASKMGR_LOCKED};
    use std::sync::atomic::Ordering;

    const WH_KEYBOARD_LL: i32 = 13;
    const WM_QUIT: u32 = 0x0012;
    const LLKHF_ALTDOWN: u32 = 0x20;
    const VK_TAB: u32 = 0x09;
    const VK_ESCAPE: u32 = 0x1B;
    const VK_LEFT: u32 = 0x25;
    const VK_RIGHT: u32 = 0x27;
    const VK_SNAPSHOT: u32 = 0x2C;
    const VK_F3: u32 = 0x72;
    const VK_F4: u32 = 0x73;
    const VK_F5: u32 = 0x74;
    const VK_F7: u32 = 0x76;
    const VK_F12: u32 = 0x7B;
    const VK_LWIN: u32 = 0x5B;
    const VK_RWIN: u32 = 0x5C;
    const VK_C: u32 = 0x43;
    const VK_F: u32 = 0x46;
    const VK_G: u32 = 0x47;
    const VK_I: u32 = 0x49;
    const VK_J: u32 = 0x4A;
    const VK_N: u32 = 0x4E;
    const VK_O: u32 = 0x4F;
    const VK_P: u32 = 0x50;
    const VK_R: u32 = 0x52;
    const VK_S: u32 = 0x53;
    const VK_U: u32 = 0x55;
    const VK_CONTROL: i32 = 0x11;
    const VK_SHIFT: i32 = 0x10;

    #[repr(C)]
    struct KbdLlHookStruct {
        vk_code: u32,
        scan_code: u32,
        flags: u32,
        time: u32,
        dw_extra_info: usize,
    }

    #[repr(C)]
    struct Msg {
        hwnd: isize,
        message: u32,
        w_param: usize,
        l_param: isize,
        time: u32,
        pt_x: i32,
        pt_y: i32,
    }

    extern "system" {
        fn SetWindowsHookExW(
            id_hook: i32,
            lpfn: unsafe extern "system" fn(i32, usize, isize) -> isize,
            hmod: isize,
            dw_thread_id: u32,
        ) -> isize;
        fn UnhookWindowsHookEx(hhk: isize) -> i32;
        fn CallNextHookEx(hhk: isize, n_code: i32, w_param: usize, l_param: isize) -> isize;
        fn GetMessageW(lp_msg: *mut Msg, h_wnd: isize, w_msg_min: u32, w_msg_max: u32) -> i32;
        fn TranslateMessage(lp_msg: *const Msg) -> i32;
        fn DispatchMessageW(lp_msg: *const Msg) -> isize;
        fn GetCurrentThreadId() -> u32;
        fn PostThreadMessageW(id_thread: u32, msg: u32, w_param: usize, l_param: isize) -> i32;
        fn GetAsyncKeyState(v_key: i32) -> i16;
        fn GetForegroundWindow() -> isize;
        fn GetWindowThreadProcessId(h_wnd: isize, lpdw_process_id: *mut u32) -> u32;
        fn GetCurrentProcessId() -> u32;
        fn FindWindowW(lp_class_name: *const u16, lp_window_name: *const u16) -> isize;
        fn ShowWindow(h_wnd: isize, n_cmd_show: i32) -> i32;
        fn SetWindowPos(
            h_wnd: isize,
            h_wnd_insert_after: isize,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            u_flags: u32,
        ) -> i32;
    }

    pub fn keep_window_topmost(hwnd_raw: isize) {
        const HWND_TOPMOST: isize = -1;
        const SWP_NOSIZE: u32 = 0x0001;
        const SWP_NOMOVE: u32 = 0x0002;
        const SWP_NOACTIVATE: u32 = 0x0010;
        unsafe {
            SetWindowPos(
                hwnd_raw,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }

    pub fn set_task_manager_disabled(disabled: bool) {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let val = if disabled { "1" } else { "0" };
        let _ = std::process::Command::new("reg")
            .args([
                "add",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Policies\System",
                "/v",
                "DisableTaskMgr",
                "/t",
                "REG_DWORD",
                "/d",
                val,
                "/f",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
    }

    pub fn set_taskbar_visible(visible: bool) {
        const SW_HIDE: i32 = 0;
        const SW_SHOW: i32 = 5;
        let cmd = if visible { SW_SHOW } else { SW_HIDE };
        let primary: Vec<u16> = "Shell_TrayWnd\0".encode_utf16().collect();
        let secondary: Vec<u16> = "Shell_SecondaryTrayWnd\0".encode_utf16().collect();
        unsafe {
            let hwnd = FindWindowW(primary.as_ptr(), std::ptr::null());
            if hwnd != 0 {
                ShowWindow(hwnd, cmd);
            }
            let hwnd2 = FindWindowW(secondary.as_ptr(), std::ptr::null());
            if hwnd2 != 0 {
                ShowWindow(hwnd2, cmd);
            }
        }
    }

    fn is_self_foreground() -> bool {
        unsafe {
            let fg = GetForegroundWindow();
            if fg == 0 {
                return false;
            }
            let mut pid: u32 = 0;
            GetWindowThreadProcessId(fg, &mut pid);
            pid != 0 && pid == GetCurrentProcessId()
        }
    }

    unsafe extern "system" fn ll_keyboard_proc(
        n_code: i32,
        w_param: usize,
        l_param: isize,
    ) -> isize {
        if n_code >= 0 {
            let kb = &*(l_param as *const KbdLlHookStruct);
            let vk = kb.vk_code;
            let ctrl_down = (GetAsyncKeyState(VK_CONTROL) as u16 & 0x8000) != 0;
            let shift_down = (GetAsyncKeyState(VK_SHIFT) as u16 & 0x8000) != 0;
            let alt_down = (kb.flags & LLKHF_ALTDOWN) != 0;

            if TASKMGR_LOCKED.load(Ordering::Relaxed) && ctrl_down && shift_down && vk == VK_ESCAPE {
                return 1;
            }

            let is_browser_key = vk == VK_SNAPSHOT
                || vk == VK_F3
                || vk == VK_F5
                || vk == VK_F7
                || vk == VK_F12
                || (alt_down && (vk == VK_LEFT || vk == VK_RIGHT))
                || (ctrl_down
                    && !shift_down
                    && (vk == VK_F
                        || vk == VK_G
                        || vk == VK_N
                        || vk == VK_O
                        || vk == VK_P
                        || vk == VK_R
                        || vk == VK_S
                        || vk == VK_U))
                || (ctrl_down && shift_down && (vk == VK_C || vk == VK_I || vk == VK_J));

            if KIOSK_LOCKED.load(Ordering::Relaxed) {
                let block = vk == VK_LWIN
                    || vk == VK_RWIN
                    || is_browser_key
                    || (alt_down && (vk == VK_TAB || vk == VK_ESCAPE || vk == VK_F4))
                    || (ctrl_down && vk == VK_ESCAPE);

                if block {
                    return 1;
                }
            } else if !cfg!(debug_assertions) && is_browser_key && is_self_foreground() {
                return 1;
            }
        }
        CallNextHookEx(0, n_code, w_param, l_param)
    }

    pub fn start_hook() {
        if HOOK_THREAD_ID.load(Ordering::SeqCst) != 0 {
            return;
        }
        std::thread::spawn(|| unsafe {
            let tid = GetCurrentThreadId();
            HOOK_THREAD_ID.store(tid, Ordering::SeqCst);
            let hook = SetWindowsHookExW(WH_KEYBOARD_LL, ll_keyboard_proc, 0, 0);
            if hook != 0 {
                let mut msg = std::mem::zeroed::<Msg>();
                while GetMessageW(&mut msg, 0, 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                UnhookWindowsHookEx(hook);
            }
            HOOK_THREAD_ID.store(0, Ordering::SeqCst);
        });
    }

    pub fn stop_hook() {
        let tid = HOOK_THREAD_ID.swap(0, Ordering::SeqCst);
        if tid != 0 {
            unsafe {
                PostThreadMessageW(tid, WM_QUIT, 0, 0);
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod win_hook {
    pub fn start_hook() {}
    pub fn stop_hook() {}
    pub fn set_taskbar_visible(_visible: bool) {}
    pub fn set_task_manager_disabled(_disabled: bool) {}
    pub fn keep_window_topmost(_hwnd_raw: isize) {}
}

pub fn set_timer_strip_topmost(app: &tauri::AppHandle, active: bool) {
    TIMER_STRIP_ACTIVE.store(active, Ordering::SeqCst);
    if !active {
        return;
    }
    if TIMER_KEEPER_RUNNING
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return;
    }
    let app_clone = app.clone();
    std::thread::spawn(move || {
        loop {
            if !TIMER_STRIP_ACTIVE.load(Ordering::SeqCst) {
                break;
            }
            if let Some(bar) = app_clone.get_webview_window("timer-bar") {
                if let Ok(true) = bar.is_visible() {
                    #[cfg(target_os = "windows")]
                    if let Ok(hwnd) = bar.hwnd() {
                        win_hook::keep_window_topmost(hwnd.0 as isize);
                    }
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(350));
        }
        TIMER_KEEPER_RUNNING.store(false, Ordering::SeqCst);
    });
}

pub fn set_taskbar_visible(visible: bool) {
    win_hook::set_taskbar_visible(visible);
}

pub fn start_release_shortcut_hook() {
    if !cfg!(debug_assertions) {
        win_hook::start_hook();
    }
}

pub fn set_task_manager_disabled(disabled: bool) {
    TASKMGR_LOCKED.store(disabled, Ordering::SeqCst);
    if disabled || !cfg!(debug_assertions) {
        win_hook::start_hook();
    } else if !KIOSK_LOCKED.load(Ordering::SeqCst) {
        win_hook::stop_hook();
    }
    win_hook::set_task_manager_disabled(disabled);
}

#[tauri::command]
pub fn set_task_manager_lock(disabled: bool) -> Result<(), String> {
    set_task_manager_disabled(disabled);
    Ok(())
}

#[tauri::command]
pub fn set_kiosk_lock(app: tauri::AppHandle, locked: bool) -> Result<(), String> {
    KIOSK_LOCKED.store(locked, Ordering::SeqCst);

    if let Some(win) = app.get_webview_window("main") {
        let _ = win.set_skip_taskbar(true);
        let _ = win.set_always_on_top(locked);
        let _ = win.set_fullscreen(true);
        let _ = win.set_focus();
    }

    if locked || TASKMGR_LOCKED.load(Ordering::SeqCst) || !cfg!(debug_assertions) {
        win_hook::start_hook();
    } else {
        win_hook::stop_hook();
    }

    Ok(())
}
