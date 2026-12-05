use std::ffi::{c_void, OsStr};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::atomic::{AtomicIsize, AtomicU64, Ordering};
use std::sync::{Mutex, Once};

use windows::core::PCWSTR;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
    DWMWCP_ROUND,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW, CreatePen,
    CreateRoundRectRgn, CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, EndPaint, FillRect,
    GetDC, GetDeviceCaps, GetStockObject, LineTo, MoveToEx, ReleaseDC, RoundRect, SelectObject,
    SetBkMode, SetTextColor, SetWindowRgn, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS,
    DEFAULT_CHARSET, DEFAULT_PITCH, DT_CENTER, DT_END_ELLIPSIS, DT_NOPREFIX, DT_SINGLELINE,
    DT_VCENTER, FF_SWISS, LOGPIXELSX, NULL_BRUSH, OUT_DEFAULT_PRECIS, PAINTSTRUCT, PS_SOLID,
    SRCCOPY, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, GetWindowLongPtrW, KillTimer,
    LoadCursorW, PostMessageW, PostQuitMessage, RegisterClassExW, SetTimer, SetWindowLongPtrW,
    ShowWindow, SystemParametersInfoW, TranslateMessage, CREATESTRUCTW, CW_USEDEFAULT,
    GWLP_USERDATA, IDC_HAND, MSG, SPI_GETWORKAREA, SW_SHOWNOACTIVATE, WM_CLOSE, WM_DESTROY,
    WM_LBUTTONDOWN, WM_NCCREATE, WM_NCDESTROY, WM_PAINT, WM_TIMER, WNDCLASSEXW, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

const HUD_TIMER_ID: usize = 1;
const HUD_DURATION_MS: u32 = 3500;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

static REGISTER_CLASS_ONCE: Once = Once::new();
static CURRENT_HUD_HWND: AtomicIsize = AtomicIsize::new(0);
static HUD_GENERATION: AtomicU64 = AtomicU64::new(0);
static HUD_CREATION_LOCK: Mutex<()> = Mutex::new(());

struct ToastPayload {
    title: String,
    file_name: String,
    clip_path: String,
    is_dark: bool,
    dpi: i32,
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF((r as u32) | ((g as u32) << 8) | ((b as u32) << 16))
}

fn scale(px: i32, dpi: i32) -> i32 {
    (px * dpi + 48) / 96
}

fn get_system_dpi() -> i32 {
    unsafe {
        let hdc = GetDC(HWND::default());
        if hdc.is_invalid() {
            return 96;
        }
        let dpi = GetDeviceCaps(hdc, LOGPIXELSX);
        ReleaseDC(HWND::default(), hdc);
        if dpi > 0 { dpi } else { 96 }
    }
}

fn ensure_window_class() {
    REGISTER_CLASS_ONCE.call_once(|| unsafe {
        let hmodule = GetModuleHandleW(None).unwrap_or_default();
        let class_name = to_wide("RewindHudToastClass");
        let cursor = LoadCursorW(None, IDC_HAND).unwrap_or_default();
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(hud_wnd_proc),
            hInstance: hmodule.into(),
            hCursor: cursor,
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };
        let _ = RegisterClassExW(&wc);
    });
}

/// Shows a non-activating Windows toast popup at the bottom-right work area.
/// Clicking opens Explorer selecting the saved clip; auto-closes after 3.5 seconds.
pub fn show_toast(
    file_name: &str,
    duration: i32,
    clip_path: &str,
    is_dark: bool,
    saved_label: &str,
) {
    let my_gen = HUD_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let prev = CURRENT_HUD_HWND.swap(0, Ordering::SeqCst);
    if prev != 0 {
        unsafe {
            let _ = PostMessageW(HWND(prev as *mut _), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }

    let title = if saved_label.is_empty() {
        format!("Replay saved ({}s)", duration)
    } else if saved_label.contains("{0}") {
        saved_label.replace("{0}", &duration.to_string())
    } else {
        saved_label.to_string()
    };

    let payload = ToastPayload {
        title,
        file_name: file_name.to_string(),
        clip_path: clip_path.to_string(),
        is_dark,
        dpi: get_system_dpi(),
    };

    std::thread::spawn(move || unsafe {
        ensure_window_class();
        let hmodule = GetModuleHandleW(None).unwrap_or_default();
        let class_name = to_wide("RewindHudToastClass");
        let win_name = to_wide("Rewind HUD");

        let dpi = payload.dpi;
        let is_dark = payload.is_dark;
        let width = scale(344, dpi);
        let height = scale(66, dpi);
        let margin_r = scale(18, dpi);
        let margin_b = scale(18, dpi);

        let mut work_area = RECT::default();
        let ok = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut work_area as *mut RECT as *mut _),
            Default::default(),
        )
        .is_ok();

        let (x, y) = if ok {
            (
                work_area.right - width - margin_r,
                work_area.bottom - height - margin_b,
            )
        } else {
            (CW_USEDEFAULT, CW_USEDEFAULT)
        };

        let hwnd = {
            let _create_guard = HUD_CREATION_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            if HUD_GENERATION.load(Ordering::SeqCst) != my_gen {
                return;
            }
            let stale = CURRENT_HUD_HWND.swap(0, Ordering::SeqCst);
            if stale != 0 {
                let _ = PostMessageW(HWND(stale as *mut _), WM_CLOSE, WPARAM(0), LPARAM(0));
            }

            let mut payload_slot: Option<Box<ToastPayload>> = Some(Box::new(payload));
            let Ok(h) = CreateWindowExW(
                WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
                PCWSTR(class_name.as_ptr()),
                PCWSTR(win_name.as_ptr()),
                WS_POPUP,
                x,
                y,
                width,
                height,
                None,
                None,
                hmodule,
                Some((&mut payload_slot as *mut Option<Box<ToastPayload>>).cast::<c_void>()),
            ) else {
                // `payload_slot` automatically drops here if WM_NCCREATE did not `.take()` it.
                return;
            };
            CURRENT_HUD_HWND.store(h.0 as isize, Ordering::SeqCst);
            h
        };

        let dark_val: i32 = if is_dark { 1 } else { 0 };
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark_val as *const i32 as *const _,
            std::mem::size_of::<i32>() as u32,
        );
        let corner = DWMWCP_ROUND.0;
        let dwm_rounded = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const i32 as *const _,
            std::mem::size_of::<i32>() as u32,
        )
        .is_ok();

        if !dwm_rounded {
            let rgn = CreateRoundRectRgn(0, 0, width + 1, height + 1, scale(12, dpi), scale(12, dpi));
            if !rgn.is_invalid() && SetWindowRgn(hwnd, rgn, true) == 0 {
                let _ = DeleteObject(rgn);
            }
        }

        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        let _ = SetTimer(hwnd, HUD_TIMER_ID, HUD_DURATION_MS, None);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    });
}

fn open_clip_in_explorer(clip_path: &str) {
    if clip_path.is_empty() {
        return;
    }
    let clean_path = clip_path.replace('/', "\\").replace('"', "");
    let _ = Command::new("explorer.exe")
        .raw_arg(format!("/select,\"{}\"", clean_path))
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
}

unsafe extern "system" fn hud_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_NCCREATE => {
            let cs = &*(lparam.0 as *const CREATESTRUCTW);
            let slot_ptr = cs.lpCreateParams as *mut Option<Box<ToastPayload>>;
            if !slot_ptr.is_null() {
                if let Some(boxed) = (*slot_ptr).take() {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(boxed) as isize);
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_PAINT => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const ToastPayload;
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            if !ptr.is_null() {
                paint_toast(hwnd, hdc, &*ptr);
            }
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const ToastPayload;
            if !ptr.is_null() {
                let path = (*ptr).clip_path.clone();
                open_clip_in_explorer(&path);
            }
            let _ = KillTimer(hwnd, HUD_TIMER_ID);
            let _ = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
            LRESULT(0)
        }
        WM_TIMER => {
            if wparam.0 == HUD_TIMER_ID {
                let _ = KillTimer(hwnd, HUD_TIMER_ID);
                let _ = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            let _ = CURRENT_HUD_HWND.compare_exchange(
                hwnd.0 as isize,
                0,
                Ordering::SeqCst,
                Ordering::SeqCst,
            );
            PostQuitMessage(0);
            LRESULT(0)
        }
        WM_NCDESTROY => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ToastPayload;
            if !ptr.is_null() {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                drop(Box::from_raw(ptr));
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn paint_toast(hwnd: HWND, hdc_screen: windows::Win32::Graphics::Gdi::HDC, data: &ToastPayload) {
    let mut rc = RECT::default();
    let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut rc);
    let w = rc.right - rc.left;
    let h = rc.bottom - rc.top;
    if w <= 0 || h <= 0 {
        return;
    }

    let hdc = CreateCompatibleDC(hdc_screen);
    let bmp = CreateCompatibleBitmap(hdc_screen, w, h);
    let old_bmp = SelectObject(hdc, bmp);

    let dpi = data.dpi;
    let (bg_col, border_col, badge_bg, badge_border, check_col, text_pri, text_sec, btn_bg, btn_border) =
        if data.is_dark {
            (
                rgb(16, 17, 21),
                rgb(29, 31, 38),
                rgb(0, 4, 53),
                rgb(37, 54, 156),
                rgb(104, 126, 248),
                rgb(242, 244, 248),
                rgb(161, 167, 181),
                rgb(21, 22, 27),
                rgb(36, 39, 49),
            )
        } else {
            (
                rgb(255, 255, 255),
                rgb(216, 220, 228),
                rgb(232, 235, 248),
                rgb(0, 4, 53),
                rgb(0, 4, 53),
                rgb(17, 19, 24),
                rgb(74, 80, 94),
                rgb(255, 255, 255),
                rgb(205, 210, 220),
            )
        };

    // Background + Border
    let bg_brush = CreateSolidBrush(bg_col);
    FillRect(hdc, &rc, bg_brush);
    let _ = DeleteObject(bg_brush);

    let border_pen = CreatePen(PS_SOLID, 1, border_col);
    let old_pen = SelectObject(hdc, border_pen);
    let old_brush = SelectObject(hdc, GetStockObject(NULL_BRUSH));
    let _ = RoundRect(hdc, 0, 0, w, h, scale(12, dpi), scale(12, dpi));
    SelectObject(hdc, old_brush);
    SelectObject(hdc, old_pen);
    let _ = DeleteObject(border_pen);

    // Left 32x32 Check Badge
    let badge_x = scale(12, dpi);
    let badge_sz = scale(32, dpi);
    let badge_y = (h - badge_sz) / 2;
    let badge_brush = CreateSolidBrush(badge_bg);
    let badge_pen = CreatePen(PS_SOLID, 1, badge_border);
    let op = SelectObject(hdc, badge_pen);
    let ob = SelectObject(hdc, badge_brush);
    let _ = RoundRect(
        hdc,
        badge_x,
        badge_y,
        badge_x + badge_sz,
        badge_y + badge_sz,
        scale(8, dpi),
        scale(8, dpi),
    );
    SelectObject(hdc, ob);
    SelectObject(hdc, op);
    let _ = DeleteObject(badge_brush);
    let _ = DeleteObject(badge_pen);

    // Checkmark vector inside badge
    let chk_pen = CreatePen(PS_SOLID, scale(2, dpi).max(2), check_col);
    let op2 = SelectObject(hdc, chk_pen);
    let cx = badge_x;
    let cy = badge_y;
    let _ = MoveToEx(hdc, cx + scale(9, dpi), cy + scale(16, dpi), None);
    let _ = LineTo(hdc, cx + scale(14, dpi), cy + scale(21, dpi));
    let _ = LineTo(hdc, cx + scale(23, dpi), cy + scale(11, dpi));
    SelectObject(hdc, op2);
    let _ = DeleteObject(chk_pen);

    // Right "Explorer" / Open pill button visual
    let btn_w = scale(56, dpi);
    let btn_h = scale(26, dpi);
    let btn_x = w - scale(12, dpi) - btn_w;
    let btn_y = (h - btn_h) / 2;
    let btn_brush = CreateSolidBrush(btn_bg);
    let btn_pen = CreatePen(PS_SOLID, 1, btn_border);
    let op3 = SelectObject(hdc, btn_pen);
    let ob3 = SelectObject(hdc, btn_brush);
    let _ = RoundRect(
        hdc,
        btn_x,
        btn_y,
        btn_x + btn_w,
        btn_y + btn_h,
        scale(8, dpi),
        scale(8, dpi),
    );
    SelectObject(hdc, ob3);
    SelectObject(hdc, op3);
    let _ = DeleteObject(btn_brush);
    let _ = DeleteObject(btn_pen);

    let font_face = to_wide("Segoe UI");
    let title_font = CreateFontW(
        -scale(13, dpi),
        0,
        0,
        0,
        600,
        0,
        0,
        0,
        DEFAULT_CHARSET.0 as u32,
        OUT_DEFAULT_PRECIS.0 as u32,
        CLIP_DEFAULT_PRECIS.0 as u32,
        CLEARTYPE_QUALITY.0 as u32,
        (DEFAULT_PITCH.0 | FF_SWISS.0) as u32,
        PCWSTR(font_face.as_ptr()),
    );
    let sub_font = CreateFontW(
        -scale(11, dpi),
        0,
        0,
        0,
        400,
        0,
        0,
        0,
        DEFAULT_CHARSET.0 as u32,
        OUT_DEFAULT_PRECIS.0 as u32,
        CLIP_DEFAULT_PRECIS.0 as u32,
        CLEARTYPE_QUALITY.0 as u32,
        (DEFAULT_PITCH.0 | FF_SWISS.0) as u32,
        PCWSTR(font_face.as_ptr()),
    );

    let _ = SetBkMode(hdc, TRANSPARENT);
    let text_left = badge_x + badge_sz + scale(10, dpi);
    let text_right = btn_x - scale(10, dpi);

    // Title
    let old_font = SelectObject(hdc, title_font);
    let _ = SetTextColor(hdc, text_pri);
    let mut title_rc = RECT {
        left: text_left,
        top: scale(13, dpi),
        right: text_right,
        bottom: scale(33, dpi),
    };
    let mut title_w = to_wide(&data.title);
    let title_len = title_w.len().saturating_sub(1);
    let _ = DrawTextW(
        hdc,
        &mut title_w[..title_len],
        &mut title_rc,
        DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX,
    );

    // Subtitle (file name)
    SelectObject(hdc, sub_font);
    let _ = SetTextColor(hdc, text_sec);
    let mut sub_rc = RECT {
        left: text_left,
        top: scale(33, dpi),
        right: text_right,
        bottom: scale(52, dpi),
    };
    let mut sub_w = to_wide(&data.file_name);
    let sub_len = sub_w.len().saturating_sub(1);
    let _ = DrawTextW(
        hdc,
        &mut sub_w[..sub_len],
        &mut sub_rc,
        DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX,
    );

    // Button label
    let _ = SetTextColor(hdc, text_pri);
    let mut btn_rc = RECT {
        left: btn_x,
        top: btn_y,
        right: btn_x + btn_w,
        bottom: btn_y + btn_h,
    };
    let mut open_w = to_wide("Open");
    let open_len = open_w.len().saturating_sub(1);
    let _ = DrawTextW(
        hdc,
        &mut open_w[..open_len],
        &mut btn_rc,
        DT_SINGLELINE | DT_VCENTER | DT_CENTER | DT_NOPREFIX,
    );

    SelectObject(hdc, old_font);
    let _ = DeleteObject(title_font);
    let _ = DeleteObject(sub_font);

    let _ = BitBlt(hdc_screen, 0, 0, w, h, hdc, 0, 0, SRCCOPY);
    SelectObject(hdc, old_bmp);
    let _ = DeleteObject(bmp);
    let _ = DeleteDC(hdc);
}
