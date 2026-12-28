#![windows_subsystem = "windows"]

mod dialog;
mod media;
mod schedule;
mod screen;
mod settings;
#[cfg(test)]
mod tests;

use media::Image;
use schedule::Clock;
use settings::Settings;
use std::{
    cell::RefCell,
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
    result::Result::Ok,
    time::Instant,
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::{Gdi::*, GdiPlus::*},
        System::{LibraryLoader::GetModuleHandleW, RemoteDesktop::*},
        UI::{
            Controls::*,
            Input::KeyboardAndMouse::{IsWindowEnabled, VK_ESCAPE},
            Shell::*,
            WindowsAndMessaging::*,
        },
    },
};

const HOST: *const u16 = w!("ProtectMyEyes.Host");
const SCREEN: *const u16 = w!("ProtectMyEyes.Break");
const CLOCK: usize = 1;
const FRAME: usize = 2;
const FINISH: u32 = WM_APP + 1;
const SCREEN_ERROR: u32 = WM_APP + 2;
const TIMER_ERROR: u32 = WM_APP + 3;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

unsafe fn warn(h: HWND, message: &str) {
    MessageBoxW(
        h,
        wide(message).as_ptr(),
        w!("ProtectMyEyes"),
        MB_ICONWARNING,
    );
}

struct App {
    settings: Settings,
    clock: Clock,
    screens: Vec<HWND>,
    image: Option<Image>,
    tips: Vec<u16>,
    hint: Vec<u16>,
}

thread_local! {
    static TASKBAR_CREATED: u32 = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) };
    static APP: RefCell<App> = RefCell::new(App {
        settings: Settings::default(),
        clock: Clock::new(Instant::now()),
        screens: vec![],
        image: None,
        tips: vec![],
        hint: vec![],
    });
}

impl App {
    unsafe fn hide(&mut self, host: HWND) {
        KillTimer(host, FRAME);
        KillTimer(host, CLOCK);
        for h in self.screens.drain(..) {
            DestroyWindow(h);
        }
        self.image = None;
    }

    unsafe fn restart(&mut self, host: HWND) {
        self.hide(host);
        self.clock.reset(Instant::now());
        self.arm(host);
    }

    unsafe fn arm(&self, host: HWND) {
        let remaining = self.clock.remaining(Instant::now(), &self.settings);
        let mut ms = remaining.as_nanos().div_ceil(1_000_000);
        if self.clock.on_break() && ms > 0 {
            ms = (ms - 1) % 1000 + 1;
        }
        if SetTimer(host, CLOCK, ms.min(USER_TIMER_MAXIMUM as u128) as u32, None) == 0 {
            PostMessageW(host, TIMER_ERROR, 0, 0);
        }
    }

    unsafe fn show(&mut self, host: HWND, automatic: bool) {
        if self.clock.locked() || self.clock.on_break() {
            return;
        }
        self.screens = screen::create(host, self.settings.screen_scope == 1);
        if self.screens.is_empty() {
            self.restart(host);
            PostMessageW(host, SCREEN_ERROR, 0, 0);
            return;
        }
        self.image = self
            .settings
            .background_media_path
            .as_deref()
            .and_then(|p| Image::load(p));
        let hint = "双击或按 Esc 结束休息";
        self.tips = wide(&self.settings.tips);
        self.hint = match self.clock.skips {
            0 => wide(hint),
            n => wide(&format!("{hint}    ·    已跳过 {n} 次")),
        };
        self.clock.begin(Instant::now(), automatic);
        self.arm(host);
        if let Some(delay) = self.image.as_ref().and_then(Image::delay) {
            SetTimer(host, FRAME, delay, None);
        }
        for &h in &self.screens {
            ShowWindow(h, SW_SHOWNOACTIVATE);
            InvalidateRect(h, null(), 0);
        }
        SetForegroundWindow(self.screens[0]);
    }

    unsafe fn finish(&mut self, host: HWND) {
        if self.clock.on_break() {
            self.clock.finish(Instant::now(), &self.settings);
            self.hide(host);
            self.arm(host);
        }
    }

    unsafe fn tick(&mut self, host: HWND, timer: usize) {
        if self.clock.locked() {
            return;
        }
        let left = self.clock.remaining(Instant::now(), &self.settings);
        if left.is_zero() {
            if self.clock.on_break() {
                self.finish(host);
            } else {
                self.show(host, true);
            }
            return;
        }
        if timer == FRAME {
            let Some(delay) = self.image.as_mut().and_then(Image::advance) else {
                KillTimer(host, FRAME);
                return;
            };
            SetTimer(host, FRAME, delay, None);
        } else {
            self.arm(host);
        }
        for &h in &self.screens {
            screen::refresh(h, timer == FRAME);
        }
    }
}

unsafe fn tray(host: HWND, action: u32) -> bool {
    let mut data: NOTIFYICONDATAW = zeroed();
    data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    data.hWnd = host;
    data.uID = 1;
    data.uCallbackMessage = WM_APP;
    data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    data.hIcon = LoadImageW(
        GetModuleHandleW(null()),
        1 as _,
        IMAGE_ICON,
        GetSystemMetrics(SM_CXSMICON),
        GetSystemMetrics(SM_CYSMICON),
        LR_SHARED,
    );
    let mut tip = [0; 128];
    let name = wide("ProtectMyEyes · 护眼提醒");
    tip[..name.len()].copy_from_slice(&name);
    data.szTip = tip;
    Shell_NotifyIconW(action, &data) != 0
}

unsafe fn menu(host: HWND) {
    let menu = CreatePopupMenu();
    AppendMenuW(menu, MF_STRING, 1, w!("设置"));
    AppendMenuW(menu, MF_STRING, 2, w!("立即护眼"));
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    AppendMenuW(menu, MF_STRING, 3, w!("退出"));
    let mut p = zeroed();
    GetCursorPos(&mut p);
    SetForegroundWindow(host);
    TrackPopupMenu(
        menu,
        TPM_RIGHTBUTTON | TPM_BOTTOMALIGN,
        p.x,
        p.y,
        0,
        host,
        null(),
    );
    DestroyMenu(menu);
    PostMessageW(host, WM_NULL, 0, 0);
}

unsafe extern "system" fn host_proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // Windows can deliver session or tray messages during a synchronous window change.
    if matches!(
        msg,
        WM_APP | WM_COMMAND | WM_TIMER | FINISH | WM_WTSSESSION_CHANGE
    ) && APP.with(|state| state.try_borrow_mut().is_err())
    {
        PostMessageW(h, msg, w, l);
        return 0;
    }
    match msg {
        WM_APP if IsWindowEnabled(h) != 0 => match l as u32 {
            WM_RBUTTONUP => menu(h),
            WM_LBUTTONUP => dialog::open(h),
            _ => {}
        },
        WM_COMMAND if IsWindowEnabled(h) != 0 => match w {
            1 => dialog::open(h),
            2 => APP.with_borrow_mut(|a| a.show(h, false)),
            3 => PostQuitMessage(0),
            _ => {}
        },
        WM_TIMER if matches!(w, CLOCK | FRAME) => APP.with_borrow_mut(|a| a.tick(h, w)),
        FINISH => APP.with_borrow_mut(|a| a.finish(h)),
        WM_WTSSESSION_CHANGE => APP.with_borrow_mut(|a| match w as u32 {
            WTS_SESSION_LOCK => {
                a.clock.lock();
                a.hide(h);
            }
            WTS_SESSION_UNLOCK | WTS_SESSION_LOGON => a.restart(h),
            _ => {}
        }),
        WM_CLOSE => PostQuitMessage(0),
        SCREEN_ERROR => warn(h, "无法创建护眼屏。"),
        TIMER_ERROR => {
            APP.with_borrow_mut(|a| a.hide(h));
            warn(h, "无法启动计时器，程序将退出。");
            PostQuitMessage(1);
        }
        m if m >= 0xc000 && TASKBAR_CREATED.with(|id| *id == m) => {
            tray(h, NIM_ADD);
        }
        _ => return DefWindowProcW(h, msg, w, l),
    }
    0
}

unsafe fn run() {
    let settings = match Settings::load() {
        Ok(s) => s,
        Err(e) => {
            warn(
                null_mut(),
                &format!("无法读取 settings.json，原文件已保留。本次使用默认设置。\n{e}"),
            );
            Settings::default()
        }
    };
    InitCommonControls();
    let instance = GetModuleHandleW(null());
    let mut class: WNDCLASSW = zeroed();
    class.hInstance = instance;
    class.hIcon = LoadIconW(instance, 1 as _);
    class.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
    class.style = CS_DBLCLKS;
    for (name, proc) in [(HOST, host_proc as _), (SCREEN, screen::proc as _)] {
        class.lpszClassName = name;
        class.lpfnWndProc = Some(proc);
        if RegisterClassW(&class) == 0 {
            return warn(null_mut(), "无法注册窗口。");
        }
    }
    let host = CreateWindowExW(
        WS_EX_TOOLWINDOW,
        HOST,
        w!("ProtectMyEyes"),
        WS_POPUP,
        0,
        0,
        1,
        1,
        null_mut(),
        null_mut(),
        instance,
        null(),
    );
    if host.is_null() || !tray(host, NIM_ADD) {
        return warn(null_mut(), "无法创建托盘图标。");
    }
    if WTSRegisterSessionNotification(host, NOTIFY_FOR_THIS_SESSION) == 0 {
        warn(host, "无法监听锁屏和解锁事件。");
    }
    APP.with_borrow_mut(|a| {
        a.settings = settings;
        a.restart(host);
    });
    let mut msg = zeroed();
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    APP.with_borrow_mut(|a| a.hide(host));
    WTSUnRegisterSessionNotification(host);
    tray(host, NIM_DELETE);
    DestroyWindow(host);
}

fn main() {
    unsafe {
        let mut token = 0;
        let mut input: GdiplusStartupInput = zeroed();
        input.GdiplusVersion = 1;
        if GdiplusStartup(&mut token, &input, null_mut()) != 0 {
            return warn(null_mut(), "无法初始化 GDI+。");
        }
        BufferedPaintInit();
        run();
        BufferedPaintUnInit();
        GdiplusShutdown(token);
    }
}
