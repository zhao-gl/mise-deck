//! Windows desktop integration for Mise Deck:
//! - taskbar / Alt+Tab icon from the embedded multi-size `app-icon.ico`
//! - notification-area (system tray) icon with a small context menu
//!
//! The tray icon lives on a dedicated thread that owns a hidden top-level
//! window and a plain Win32 message loop, independent of GPUI's own event
//! loop. "Show" restores/foregrounds the GPUI window; "Quit" posts WM_CLOSE to
//! it so GPUI's normal close path (`on_window_closed` → `cx.quit()`) runs.

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;
    use std::mem::{size_of, zeroed};
    use std::ptr;
    use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};
    use std::sync::mpsc;
    use std::thread::{self, JoinHandle};
    use std::time::Duration;

    use windows_sys::Win32::Foundation::{
        CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, POINT,
        SetLastError, WPARAM,
    };
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::Threading::CreateMutexW;
    use windows_sys::Win32::UI::Shell::{
        NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
        SetCurrentProcessExplicitAppUserModelID, Shell_NotifyIconW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
        DispatchMessageW, FindWindowW, GetCursorPos, GetMessageW, GetSystemMetrics, ICON_BIG,
        ICON_SMALL, IMAGE_ICON, IsIconic, LR_DEFAULTCOLOR, LoadImageW, MF_SEPARATOR, MF_STRING,
        MSG, PostMessageW, PostQuitMessage, RegisterClassW, RegisterWindowMessageW, SM_CXICON,
        SM_CXSMICON, SM_CYICON, SM_CYSMICON, SW_RESTORE, SW_SHOW, SendMessageW,
        SetForegroundWindow, ShowWindow, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON,
        TrackPopupMenu, TranslateMessage, WM_APP, WM_CLOSE, WM_CONTEXTMENU, WM_DESTROY,
        WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_NULL, WM_RBUTTONUP, WM_SETICON, WNDCLASSW,
    };
    use windows_sys::w;

    /// Embedded icon group ID from `assets/app-icon.rc`.
    const ICON_RESOURCE_ID: *const u16 = 1usize as *const u16;
    const TRAY_UID: u32 = 1;
    const TRAY_CALLBACK_MSG: u32 = WM_APP + 1;
    const CMD_SHOW: usize = 1;
    const CMD_QUIT: usize = 2;

    static TASKBAR_CREATED_MSG: AtomicU32 = AtomicU32::new(0);
    static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);

    pub struct Tray {
        hwnd: isize,
        thread: Option<JoinHandle<()>>,
    }

    impl Tray {
        pub fn shutdown(mut self) {
            if let Some(handle) = self.thread.take() {
                if self.hwnd != 0 {
                    unsafe {
                        PostMessageW(self.hwnd as HWND, WM_CLOSE, 0, 0);
                    }
                }
                let _ = handle.join();
            }
        }
    }

    /// 单实例保护：创建命名互斥量，若已有实例则切回它的主窗口并返回 false。
    /// 返回 true 表示当前进程是唯一实例，可以继续正常启动。
    pub fn acquire_single_instance() -> bool {
        static INSTANCE_MUTEX: AtomicIsize = AtomicIsize::new(0);
        unsafe {
            // 先清掉上一次 API 的错误码，避免误判为 “已存在”。
            SetLastError(0);
            let handle = CreateMutexW(ptr::null(), 0, w!("Local\\MiseDeck.SingleInstance"));
            if handle.is_null() {
                // 创建失败时宁可放行，也不要让用户完全打不开应用。
                return true;
            }
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let _ = CloseHandle(handle);
                // 第一个实例可能还在创建窗口，短暂轮询一下再把窗口恢复并置前。
                for _ in 0..40 {
                    if !main_window().is_null() {
                        show_main_window();
                        break;
                    }
                    thread::sleep(Duration::from_millis(25));
                }
                return false;
            }
            INSTANCE_MUTEX.store(handle as isize, Ordering::Relaxed);
            true
        }
    }

    /// Give the process a stable AppUserModelID so the taskbar groups Mise
    /// Deck's button with its own icon and pinned shortcut.
    pub fn init_process_identity() {
        unsafe {
            let _ = SetCurrentProcessExplicitAppUserModelID(w!("Mise.Deck.Desktop.1"));
        }
    }

    fn main_window() -> HWND {
        let cached = MAIN_HWND.load(Ordering::Relaxed);
        if cached != 0 {
            return cached as HWND;
        }
        unsafe {
            let hwnd = FindWindowW(w!("Zed::Window"), w!("Mise Deck"));
            let hwnd = if hwnd.is_null() {
                FindWindowW(ptr::null(), w!("Mise Deck"))
            } else {
                hwnd
            };
            if !hwnd.is_null() {
                MAIN_HWND.store(hwnd as isize, Ordering::Relaxed);
            }
            hwnd
        }
    }

    /// Set crisp large/small icons on the GPUI window (Explorer + taskbar).
    pub fn apply_window_icons() {
        let hwnd = main_window();
        if hwnd.is_null() {
            return;
        }
        unsafe {
            let hinstance = GetModuleHandleW(ptr::null());
            let big = LoadImageW(
                hinstance,
                ICON_RESOURCE_ID,
                IMAGE_ICON,
                GetSystemMetrics(SM_CXICON),
                GetSystemMetrics(SM_CYICON),
                LR_DEFAULTCOLOR,
            );
            if !big.is_null() {
                SendMessageW(hwnd, WM_SETICON, ICON_BIG as WPARAM, big as LPARAM);
            }
            let small = LoadImageW(
                hinstance,
                ICON_RESOURCE_ID,
                IMAGE_ICON,
                GetSystemMetrics(SM_CXSMICON),
                GetSystemMetrics(SM_CYSMICON),
                LR_DEFAULTCOLOR,
            );
            if !small.is_null() {
                SendMessageW(hwnd, WM_SETICON, ICON_SMALL as WPARAM, small as LPARAM);
            }
        }
    }

    pub fn install() -> Option<Tray> {
        // Make sure the main window handle is cached before the tray starts.
        let _ = main_window();
        let (tx, rx) = mpsc::channel::<isize>();
        let handle = thread::Builder::new()
            .name("mise-deck-tray".to_string())
            .spawn(move || unsafe {
                let taskbar_created = RegisterWindowMessageW(w!("TaskbarCreated"));
                TASKBAR_CREATED_MSG.store(taskbar_created, Ordering::Relaxed);

                let hinstance = GetModuleHandleW(ptr::null());
                let mut class: WNDCLASSW = zeroed();
                class.lpfnWndProc = Some(tray_proc);
                class.hInstance = hinstance;
                class.hIcon = LoadImageW(
                    hinstance,
                    ICON_RESOURCE_ID,
                    IMAGE_ICON,
                    GetSystemMetrics(SM_CXSMICON),
                    GetSystemMetrics(SM_CYSMICON),
                    LR_DEFAULTCOLOR,
                ) as *mut c_void;
                class.lpszClassName = w!("MiseDeckTrayWindow");
                RegisterClassW(&class);

                let hwnd = CreateWindowExW(
                    0,
                    w!("MiseDeckTrayWindow"),
                    w!("Mise Deck Tray"),
                    0,
                    0,
                    0,
                    0,
                    0,
                    ptr::null_mut(),
                    ptr::null_mut(),
                    hinstance,
                    ptr::null(),
                );
                if hwnd.is_null() {
                    let _ = tx.send(0);
                    return;
                }

                add_icon(hwnd);
                let _ = tx.send(hwnd as isize);

                // GPUI may still be creating its window when this thread
                // starts; once it exists, push the crisp large/small icons
                // onto the HWND (taskbar / Alt+Tab / window switcher).
                for _ in 0..100 {
                    if !main_window().is_null() {
                        apply_window_icons();
                        break;
                    }
                    thread::sleep(Duration::from_millis(30));
                }

                let mut msg: MSG = zeroed();
                while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&mut msg);
                }
                remove_icon(hwnd);
            })
            .ok()?;

        match rx.recv_timeout(Duration::from_secs(3)) {
            Ok(hwnd) if hwnd != 0 => Some(Tray {
                hwnd,
                thread: Some(handle),
            }),
            _ => {
                let _ = handle.join();
                None
            }
        }
    }

    fn tooltip_buffer(text: &str) -> [u16; 128] {
        let mut buf = [0u16; 128];
        let encoded: Vec<u16> = text.encode_utf16().take(126).collect();
        buf[..encoded.len()].copy_from_slice(&encoded);
        buf
    }

    fn add_icon(hwnd: HWND) {
        unsafe {
            let hinstance = GetModuleHandleW(ptr::null());
            let hicon = LoadImageW(
                hinstance,
                ICON_RESOURCE_ID,
                IMAGE_ICON,
                GetSystemMetrics(SM_CXSMICON),
                GetSystemMetrics(SM_CYSMICON),
                LR_DEFAULTCOLOR,
            );
            let mut info: NOTIFYICONDATAW = zeroed();
            info.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
            info.hWnd = hwnd;
            info.uID = TRAY_UID;
            info.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
            info.uCallbackMessage = TRAY_CALLBACK_MSG;
            info.hIcon = hicon as *mut c_void;
            info.szTip = tooltip_buffer("Mise Deck · 本地 mise 工具链");
            if Shell_NotifyIconW(NIM_ADD, &info) == 0 {
                // Explorer may not be ready yet (e.g. very early startup); the
                // TaskbarCreated broadcast triggers another attempt.
                info.uFlags = 0;
                let _ = Shell_NotifyIconW(NIM_ADD, &info);
            }
        }
    }

    fn remove_icon(hwnd: HWND) {
        unsafe {
            let mut info: NOTIFYICONDATAW = zeroed();
            info.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
            info.hWnd = hwnd;
            info.uID = TRAY_UID;
            let _ = Shell_NotifyIconW(NIM_DELETE, &info);
        }
    }

    fn show_main_window() {
        unsafe {
            let hwnd = main_window();
            if hwnd.is_null() {
                return;
            }
            if IsIconic(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            } else {
                ShowWindow(hwnd, SW_SHOW);
            }
            SetForegroundWindow(hwnd);
        }
    }

    fn quit_main_window() {
        unsafe {
            let hwnd = main_window();
            if !hwnd.is_null() {
                PostMessageW(hwnd, WM_CLOSE, 0, 0);
            }
        }
    }

    fn show_context_menu(hwnd: HWND) {
        unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return;
            }
            AppendMenuW(menu, MF_STRING, CMD_SHOW, w!("显示 Mise Deck"));
            AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
            AppendMenuW(menu, MF_STRING, CMD_QUIT, w!("退出 Mise Deck"));

            let mut cursor = POINT { x: 0, y: 0 };
            GetCursorPos(&mut cursor);
            // Required so the menu dismisses correctly when clicking elsewhere.
            SetForegroundWindow(hwnd);
            let command = TrackPopupMenu(
                menu,
                TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY,
                cursor.x,
                cursor.y,
                0,
                hwnd,
                ptr::null(),
            );
            PostMessageW(hwnd, WM_NULL, 0, 0);
            DestroyMenu(menu);

            match command as usize {
                CMD_SHOW => show_main_window(),
                CMD_QUIT => quit_main_window(),
                _ => {}
            }
        }
    }

    unsafe extern "system" fn tray_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        unsafe {
            let taskbar_created = TASKBAR_CREATED_MSG.load(Ordering::Relaxed);
            if msg == TRAY_CALLBACK_MSG {
                match (lparam as u32) & 0xFFFF {
                    WM_LBUTTONUP | WM_LBUTTONDBLCLK => show_main_window(),
                    WM_RBUTTONUP | WM_CONTEXTMENU => show_context_menu(hwnd),
                    _ => {}
                }
                0
            } else if taskbar_created != 0 && msg == taskbar_created {
                // Explorer restarted: re-register the notification icon.
                add_icon(hwnd);
                0
            } else if msg == WM_CLOSE {
                remove_icon(hwnd);
                DestroyWindow(hwnd);
                0
            } else if msg == WM_DESTROY {
                PostQuitMessage(0);
                0
            } else {
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
        }
    }
}

#[cfg(windows)]
pub use imp::{Tray, acquire_single_instance, apply_window_icons, init_process_identity, install};

#[cfg(not(windows))]
pub struct Tray;

#[cfg(not(windows))]
pub fn acquire_single_instance() -> bool {
    true
}

#[cfg(not(windows))]
impl Tray {
    pub fn shutdown(self) {}
}

#[cfg(not(windows))]
pub fn init_process_identity() {}

#[cfg(not(windows))]
pub fn apply_window_icons() {}

#[cfg(not(windows))]
pub fn install() -> Option<Tray> {
    None
}
