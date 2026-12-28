use super::*;

const BLUE: u32 = 0x6BC0FF;

fn unit(width: i32, height: i32) -> i32 {
    (height / 60).min(width / 40).max(1)
}

fn countdown_area(mut r: RECT) -> RECT {
    let u = unit(r.right, r.bottom);
    let center = r.bottom / 2;
    // Leave room for all four digits when the countdown loses a digit.
    r.left = (r.right / 2 - 12 * u).max(0);
    r.right -= r.left;
    r.top = center - 11 * u;
    r.bottom = center + (u / 4).max(2);
    r
}

pub unsafe fn refresh(h: HWND, frame: bool) {
    if frame {
        InvalidateRect(h, null(), 0);
    } else {
        let mut r = zeroed();
        GetClientRect(h, &mut r);
        InvalidateRect(h, &countdown_area(r), 0);
    }
}

unsafe extern "system" fn monitor(_: HMONITOR, _: HDC, rect: *mut RECT, data: LPARAM) -> BOOL {
    (*(data as *mut Vec<RECT>)).push(*rect);
    1
}

pub unsafe fn create(host: HWND, all: bool) -> Vec<HWND> {
    let mut monitors: Vec<RECT> = vec![];
    if all {
        EnumDisplayMonitors(
            null_mut(),
            null(),
            Some(monitor),
            &mut monitors as *mut _ as _,
        );
    }
    if monitors.is_empty() {
        monitors.push(RECT {
            left: 0,
            top: 0,
            right: GetSystemMetrics(SM_CXSCREEN),
            bottom: GetSystemMetrics(SM_CYSCREEN),
        });
    }
    let mut screens = vec![];
    for r in monitors {
        let h = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            SCREEN,
            w!("护眼休息"),
            WS_POPUP,
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            host,
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        if h.is_null() {
            for window in screens.drain(..) {
                DestroyWindow(window);
            }
            break;
        }
        screens.push(h);
    }
    screens
}

pub unsafe extern "system" fn proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_LBUTTONDBLCLK | WM_CLOSE | WM_KEYDOWN
            if msg != WM_KEYDOWN || w == VK_ESCAPE as usize =>
        {
            PostMessageW(GetWindow(h, GW_OWNER), FINISH, 0, 0);
        }
        WM_ERASEBKGND => return 1,
        WM_PAINT => {
            let mut ps = zeroed();
            let dc = BeginPaint(h, &mut ps);
            let mut r = zeroed();
            GetClientRect(h, &mut r);
            APP.with(|cell| {
                // Showing a window can synchronously paint it before the new break is ready.
                if let Ok(a) = cell.try_borrow() {
                    let mut back = null_mut();
                    let buffer =
                        BeginBufferedPaint(dc, &ps.rcPaint, BPBF_TOPDOWNDIB, null(), &mut back);
                    paint(if buffer == 0 { dc } else { back }, r.right, r.bottom, &a);
                    if buffer != 0 {
                        EndBufferedPaint(buffer, 1);
                    }
                }
            });
            EndPaint(h, &ps);
        }
        _ => return DefWindowProcW(h, msg, w, l),
    }
    0
}

unsafe fn text(dc: HDC, s: &[u16], size: i32, color: u32, mut area: RECT, flags: u32) {
    let font = CreateFontW(
        -size,
        0,
        0,
        0,
        500,
        0,
        0,
        0,
        DEFAULT_CHARSET as u32,
        0,
        0,
        ANTIALIASED_QUALITY as u32,
        0,
        w!("Microsoft YaHei UI"),
    );
    let old = SelectObject(dc, font);
    SetTextColor(dc, color.swap_bytes() >> 8);
    DrawTextW(dc, s.as_ptr(), -1, &mut area, flags | DT_NOPREFIX);
    SelectObject(dc, old);
    DeleteObject(font);
}

unsafe fn paint(dc: HDC, w: i32, h: i32, a: &App) {
    let left = a.clock.remaining(Instant::now(), &a.settings).as_secs_f64();
    let unit = unit(w, h);
    let center = h / 2;
    let mut g = null_mut();
    if GdipCreateFromHDC(dc, &mut g) == 0 {
        GdipGraphicsClear(g, 0xff0c1c2c);
        if let Some(bg) = &a.image {
            bg.draw(g, w, h);
        }
        let mut bar = null_mut();
        if GdipCreateSolidFill(0x44ffffff, &mut bar) == 0 {
            let width = unit * 14;
            let x = (w - width) / 2;
            let thickness = (unit / 4).max(2);
            GdipFillRectangleI(g, bar.cast(), x, center, width, thickness);
            GdipSetSolidFillColor(bar, 0xff000000 | BLUE);
            let remaining = (width as f64 * left / a.settings.break_seconds).round() as i32;
            GdipFillRectangleI(g, bar.cast(), x, center, remaining, thickness);
            GdipDeleteBrush(bar.cast());
        }
        GdipDeleteGraphics(g);
    } else {
        PatBlt(dc, 0, 0, w, h, BLACKNESS);
    }
    SetBkMode(dc, TRANSPARENT as i32);
    text(
        dc,
        &wide(&(left.ceil() as u64).to_string()),
        unit * 8,
        BLUE,
        RECT {
            left: 0,
            top: 0,
            right: w,
            bottom: center - unit,
        },
        DT_CENTER | DT_BOTTOM | DT_SINGLELINE,
    );
    let mut clip = zeroed();
    GetClipBox(dc, &mut clip);
    if clip.bottom <= center + unit {
        return;
    }
    text(
        dc,
        &a.tips,
        unit * 2,
        0xffffff,
        RECT {
            left: unit * 2,
            top: center + unit * 2,
            right: w - unit * 2,
            bottom: h - unit * 6,
        },
        DT_CENTER | DT_WORDBREAK | DT_END_ELLIPSIS,
    );
    text(
        dc,
        &a.hint,
        unit.max(13),
        0xd1dfef,
        RECT {
            left: unit,
            top: 0,
            right: w - unit * 2,
            bottom: h - unit * 2,
        },
        DT_RIGHT | DT_BOTTOM | DT_SINGLELINE,
    );
}

#[test]
fn countdown_refresh_covers_the_bar_but_skips_the_tip() {
    for (w, h) in [(1920, 1080), (1080, 1920), (3840, 2160)] {
        let r = countdown_area(RECT {
            left: 0,
            top: 0,
            right: w,
            bottom: h,
        });
        let u = unit(w, h);
        assert!(r.left <= w / 2 - 7 * u && r.right >= w / 2 + 7 * u);
        assert!(r.top < h / 2 - 10 * u && r.bottom >= h / 2 + (u / 4).max(2));
        assert!(r.bottom < h / 2 + 2 * u);
        assert!((r.right - r.left) * (r.bottom - r.top) < w * h / 10);
    }
}
