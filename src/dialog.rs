use super::*;
use windows_sys::Win32::UI::Controls::Dialogs::*;

pub unsafe fn open(host: HWND) {
    if DialogBoxParamW(GetModuleHandleW(null()), 2 as _, host, Some(proc), 0) == -1 {
        warn(host, "无法打开设置窗口。");
    }
}

unsafe fn text(h: HWND, id: i32) -> String {
    let edit = GetDlgItem(h, id);
    let mut buf = vec![0; GetWindowTextLengthW(edit) as usize + 1];
    let n = GetWindowTextW(edit, buf.as_mut_ptr(), buf.len() as i32);
    String::from_utf16_lossy(&buf[..n as usize]).trim().into()
}

unsafe fn browse(h: HWND) {
    let mut buf = vec![0u16; 32768];
    let mut file: OPENFILENAMEW = zeroed();
    file.lStructSize = size_of::<OPENFILENAMEW>() as u32;
    file.hwndOwner = h;
    file.lpstrFilter = w!("图片和 GIF\0*.jpg;*.jpeg;*.png;*.bmp;*.gif\0所有文件\0*.*\0");
    file.lpstrTitle = w!("选择背景图片");
    file.lpstrFile = buf.as_mut_ptr();
    file.nMaxFile = buf.len() as u32;
    file.Flags = OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR | OFN_EXPLORER;
    if GetOpenFileNameW(&mut file) != 0 {
        SetDlgItemTextW(h, 14, buf.as_ptr());
    } else if CommDlgExtendedError() != 0 {
        warn(h, "无法打开图片选择窗口。");
    }
}

unsafe fn read(h: HWND) -> Result<Settings, &'static str> {
    let work = text(h, 10).parse::<f64>().unwrap_or_default();
    if !Settings::valid_seconds(work * 60.) {
        return Err("请输入大于 0 的工作间隔。");
    }
    let seconds = text(h, 11).parse::<u32>().unwrap_or_default();
    if !(5..=3600).contains(&seconds) {
        return Err("休息时长为 5–3600 秒，请输入整数。");
    }
    let path = text(h, 14);
    if !path.is_empty() && Image::load(&path).is_none() {
        return Err("无法读取图片，请选择 JPG、PNG、BMP 或 GIF 文件。");
    }
    Ok(Settings {
        work_minutes: work,
        break_seconds: seconds.into(),
        tips: text(h, 13),
        background_media_path: (!path.is_empty()).then_some(path),
        screen_scope: (IsDlgButtonChecked(h, 18) == BST_CHECKED) as u8,
    })
}

unsafe extern "system" fn proc(h: HWND, msg: u32, w: WPARAM, _: LPARAM) -> isize {
    match msg {
        WM_INITDIALOG => {
            let s = APP.with_borrow(|a| a.settings.clone());
            let icon = LoadIconW(GetModuleHandleW(null()), 1 as _);
            SendMessageW(h, WM_SETICON, ICON_BIG as _, icon as _);
            SetDlgItemTextW(h, 10, wide(&s.work_minutes.to_string()).as_ptr());
            let spin = GetDlgItem(h, 12);
            SendMessageW(spin, UDM_SETRANGE32, 5, 3600);
            SendMessageW(spin, UDM_SETPOS32, 0, s.break_seconds.clamp(5., 3600.) as _);
            SetDlgItemTextW(h, 13, wide(&s.tips).as_ptr());
            SetDlgItemTextW(
                h,
                14,
                wide(s.background_media_path.as_deref().unwrap_or_default()).as_ptr(),
            );
            CheckRadioButton(h, 17, 18, 17 + s.screen_scope as i32);
        }
        WM_COMMAND => match (w & 0xffff) as i32 {
            15 => browse(h),
            16 => {
                SetDlgItemTextW(h, 14, w!(""));
            }
            IDOK => match read(h) {
                Err(message) => warn(h, message),
                Ok(s) => {
                    if let Err(e) = s.save() {
                        warn(h, &format!("保存设置失败，原设置未更改。\n{e}"));
                        return 1;
                    }
                    APP.with_borrow_mut(|a| {
                        a.settings = s;
                        if !a.clock.locked() {
                            a.restart(GetWindow(h, GW_OWNER));
                        }
                    });
                    EndDialog(h, 1);
                }
            },
            IDCANCEL => {
                EndDialog(h, 0);
            }
            _ => return 0,
        },
        _ => return 0,
    }
    1
}

#[test]
fn dialog_round_trips_defaults_and_rejects_invalid_times() {
    unsafe {
        InitCommonControls();
        let h = CreateDialogParamW(GetModuleHandleW(null()), 2 as _, null_mut(), Some(proc), 0);
        assert!(!h.is_null());
        assert_eq!(read(h).unwrap(), Settings::default());
        for (minutes, seconds, valid) in [
            ("0", "20", false),
            ("NaN", "20", false),
            ("1e300", "20", false),
            ("1", "4", false),
            ("1.5", "5", true),
            ("20", "3600", true),
            ("20", "3601", false),
        ] {
            SetDlgItemTextW(h, 10, wide(minutes).as_ptr());
            SetDlgItemTextW(h, 11, wide(seconds).as_ptr());
            assert_eq!(read(h).is_ok(), valid, "{minutes} / {seconds}");
        }
        DestroyWindow(h);
    }
}
