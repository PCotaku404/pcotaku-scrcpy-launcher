//! Windows-only native helpers: floating toolbar attached to the borderless
//! scrcpy window, key injection for rotation, console-break shutdown for
//! hidden recording sessions, known folders and the folder picker.

#![cfg(windows)]

use std::ffi::c_void;
use std::mem::size_of;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::{AppMsg, ToolbarAction};

pub type HWND = *mut c_void;
pub type HDC = *mut c_void;
pub type HBITMAP = *mut c_void;
pub type HGDIOBJ = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HPEN = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HICON = *mut c_void;
pub type HCURSOR = *mut c_void;
pub type HMENU = *mut c_void;
pub type HRGN = *mut c_void;
pub type LRESULT = isize;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type WNDPROC = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;

#[repr(C)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
struct MSG {
    hwnd: HWND,
    message: u32,
    w_param: WPARAM,
    l_param: LPARAM,
    time: u32,
    pt: POINT,
}
#[repr(C)]
struct PAINTSTRUCT {
    hdc: HDC,
    f_erase: i32,
    rc_paint: RECT,
    f_restore: i32,
    f_inc_update: i32,
    rgb_reserved: [u8; 32],
}
#[repr(C)]
struct WNDCLASSEXW {
    cb_size: u32,
    style: u32,
    lpfn_wnd_proc: Option<WNDPROC>,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: HINSTANCE,
    h_icon: HICON,
    h_cursor: HCURSOR,
    hbr_background: HBRUSH,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
    h_icon_sm: HICON,
}
#[repr(C)]
struct TRACKMOUSEEVENT {
    cb_size: u32,
    dw_flags: u32,
    hwnd_track: HWND,
    dw_hover_time: u32,
}
#[repr(C)]
struct BROWSEINFOW {
    hwnd_owner: HWND,
    pidl_root: *mut c_void,
    psz_display_name: *mut u16,
    lpsz_title: *const u16,
    ul_flags: u32,
    lpfn: *const c_void,
    l_param: LPARAM,
    i_image: i32,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct MOUSEINPUT {
    dx: i32,
    dy: i32,
    mouse_data: u32,
    dw_flags: u32,
    time: u32,
    dw_extra_info: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct KEYBDINPUT {
    w_vk: u16,
    w_scan: u16,
    dw_flags: u32,
    time: u32,
    dw_extra_info: usize,
}
#[repr(C)]
union InputUnion {
    mi: MOUSEINPUT,
    ki: KEYBDINPUT,
    _pad: [u8; 32],
}
#[repr(C)]
struct INPUT {
    kind: u32,
    u: InputUnion,
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassExW(wc: *const WNDCLASSEXW) -> u16;
    fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: HWND,
        menu: HMENU,
        instance: HINSTANCE,
        param: *mut c_void,
    ) -> HWND;
    fn DefWindowProcW(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT;
    fn DestroyWindow(hwnd: HWND) -> i32;
    fn ShowWindow(hwnd: HWND, cmd: i32) -> i32;
    fn GetMessageW(msg: *mut MSG, hwnd: HWND, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const MSG) -> i32;
    fn DispatchMessageW(msg: *const MSG) -> LRESULT;
    fn PostQuitMessage(code: i32);
    fn SetTimer(hwnd: HWND, id: usize, elapse: u32, func: *const c_void) -> usize;
    fn KillTimer(hwnd: HWND, id: usize) -> i32;
    fn InvalidateRect(hwnd: HWND, rect: *const RECT, erase: i32) -> i32;
    fn BeginPaint(hwnd: HWND, ps: *mut PAINTSTRUCT) -> HDC;
    fn EndPaint(hwnd: HWND, ps: *const PAINTSTRUCT) -> i32;
    fn GetWindowRect(hwnd: HWND, rect: *mut RECT) -> i32;
    fn SetWindowPos(
        hwnd: HWND,
        after: HWND,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        flags: u32,
    ) -> i32;
    fn IsWindow(hwnd: HWND) -> i32;
    fn IsWindowVisible(hwnd: HWND) -> i32;
    fn IsIconic(hwnd: HWND) -> i32;
    fn GetForegroundWindow() -> HWND;
    fn SetForegroundWindow(hwnd: HWND) -> i32;
    fn SendInput(count: u32, inputs: *const INPUT, size: i32) -> u32;
    fn PostMessageW(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> i32;
    fn EnumWindows(cb: Option<unsafe extern "system" fn(HWND, LPARAM) -> i32>, lp: LPARAM) -> i32;
    fn GetWindowThreadProcessId(hwnd: HWND, pid: *mut u32) -> u32;
    fn GetWindow(hwnd: HWND, cmd: u32) -> HWND;
    fn GetWindowTextW(hwnd: HWND, buf: *mut u16, max: i32) -> i32;
    fn DrawTextW(hdc: HDC, text: *const u16, len: i32, rect: *mut RECT, flags: u32) -> i32;
    fn LoadCursorW(instance: HINSTANCE, name: *const u16) -> HCURSOR;
    fn SetCursor(cursor: HCURSOR) -> HCURSOR;
    fn GetCursorPos(pt: *mut POINT) -> i32;
    fn SetCapture(hwnd: HWND) -> HWND;
    fn ReleaseCapture() -> i32;
    fn TrackMouseEvent(tme: *mut TRACKMOUSEEVENT) -> i32;
    fn GetWindowLongPtrW(hwnd: HWND, index: i32) -> isize;
    fn SetWindowLongPtrW(hwnd: HWND, index: i32, value: isize) -> isize;
    fn SetWindowRgn(hwnd: HWND, rgn: HRGN, redraw: i32) -> i32;
    fn FillRect(hdc: HDC, rect: *const RECT, brush: HBRUSH) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(hdc: HDC) -> HDC;
    fn CreateCompatibleBitmap(hdc: HDC, w: i32, h: i32) -> HBITMAP;
    fn SelectObject(hdc: HDC, obj: HGDIOBJ) -> HGDIOBJ;
    fn DeleteObject(obj: HGDIOBJ) -> i32;
    fn DeleteDC(hdc: HDC) -> i32;
    fn StretchBlt(dst: HDC, x: i32, y: i32, w: i32, h: i32, src: HDC, sx: i32, sy: i32, sw: i32, sh: i32, rop: u32) -> i32;
    fn SetStretchBltMode(hdc: HDC, mode: i32) -> i32;
    fn SetBrushOrgEx(hdc: HDC, x: i32, y: i32, pt: *mut POINT) -> i32;
    fn CreatePen(style: i32, width: i32, color: u32) -> HPEN;
    fn CreateSolidBrush(color: u32) -> HBRUSH;
    fn RoundRect(hdc: HDC, x0: i32, y0: i32, x1: i32, y1: i32, w: i32, h: i32) -> i32;
    fn Ellipse(hdc: HDC, x0: i32, y0: i32, x1: i32, y1: i32) -> i32;
    fn Polyline(hdc: HDC, pts: *const POINT, count: i32) -> i32;
    fn Polygon(hdc: HDC, pts: *const POINT, count: i32) -> i32;
    fn GetStockObject(index: i32) -> HGDIOBJ;
    fn CreateFontW(h: i32, w: i32, esc: i32, orient: i32, weight: i32, italic: u32, underline: u32, strike: u32, charset: u32, out_prec: u32, clip_prec: u32, quality: u32, pitch: u32, face: *const u16) -> HGDIOBJ;
    fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    fn SetTextColor(hdc: HDC, color: u32) -> u32;
    fn CreateRoundRectRgn(
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        w: i32,
        h: i32,
    ) -> HRGN;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
    fn AttachConsole(pid: u32) -> i32;
    fn FreeConsole() -> i32;
    fn GenerateConsoleCtrlEvent(event: u32, group: u32) -> i32;
    fn SetConsoleCtrlHandler(handler: Option<unsafe extern "system" fn(u32) -> i32>, add: i32) -> i32;
}
#[link(name = "shell32")]
extern "system" {
    fn SHBrowseForFolderW(bi: *mut BROWSEINFOW) -> *mut c_void;
    fn SHGetPathFromIDListW(pidl: *const c_void, path: *mut u16) -> i32;
    fn SHGetKnownFolderPath(
        id: *const c_void,
        flags: u32,
        token: *mut c_void,
        path: *mut *mut u16,
    ) -> i32;
}
#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(reserved: *mut c_void, mode: u32) -> i32;
    fn CoUninitialize();
    fn CoTaskMemFree(ptr: *mut c_void);
}

const WM_DESTROY: u32 = 0x0002;
const WM_PAINT: u32 = 0x000F;
const WM_CLOSE: u32 = 0x0010;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_TIMER: u32 = 0x0113;
const WM_NCCREATE: u32 = 0x0081;
const WM_CAPTURECHANGED: u32 = 0x0215;

const SW_HIDE: i32 = 0;
const SW_SHOWNOACTIVATE: i32 = 4;
const SW_MINIMIZE: i32 = 6;
const SWP_NOSIZE: u32 = 0x0001;
const SWP_NOZORDER: u32 = 0x0004;
const SWP_NOACTIVATE: u32 = 0x0010;
const SWP_SHOWWINDOW: u32 = 0x0040;
const GWLP_USERDATA: i32 = -21;
const GW_OWNER: u32 = 4;
const VK_MENU: u16 = 0x12;
const VK_RIGHT: u16 = 0x27;
const KEYEVENTF_KEYUP: u32 = 0x0002;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

fn px(v: f32) -> i32 {
    v.round() as i32
}

// ------------------------------------------------------------------ misc helpers

/// Known folder path by raw GUID words (see FOLDERID_* layout).
pub fn known_folder(id: &[u32; 4]) -> Option<String> {
    unsafe {
        let _ = CoInitializeEx(std::ptr::null_mut(), 0x2);
        let mut out: *mut u16 = std::ptr::null_mut();
        let hr = SHGetKnownFolderPath(id.as_ptr() as *const c_void, 0, std::ptr::null_mut(), &mut out);
        let result = if hr != 0 || out.is_null() {
            None
        } else {
            let mut len = 0usize;
            while *out.add(len) != 0 {
                len += 1;
            }
            let s = String::from_utf16_lossy(std::slice::from_raw_parts(out, len));
            CoTaskMemFree(out as *mut c_void);
            Some(s)
        };
        CoUninitialize();
        result
    }
}

pub fn pick_folder(owner: HWND) -> Result<Option<String>, String> {
    unsafe {
        let _ = CoInitializeEx(std::ptr::null_mut(), 0x2);
        let title = wide("选择文件夹");
        let mut display = [0u16; 260];
        let mut bi = BROWSEINFOW {
            hwnd_owner: owner,
            pidl_root: std::ptr::null_mut(),
            psz_display_name: display.as_mut_ptr(),
            lpsz_title: title.as_ptr(),
            // BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE | BIF_EDITBOX
            ul_flags: 0x0001 | 0x0040 | 0x0010,
            lpfn: std::ptr::null(),
            l_param: 0,
            i_image: 0,
        };
        let pidl = SHBrowseForFolderW(&mut bi);
        let result = if pidl.is_null() {
            Ok(None)
        } else {
            let mut buf = [0u16; 260];
            let ok = SHGetPathFromIDListW(pidl, buf.as_mut_ptr());
            CoTaskMemFree(pidl);
            if ok == 0 {
                Ok(None)
            } else {
                let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
                Ok(Some(String::from_utf16_lossy(&buf[..len])))
            }
        };
        CoUninitialize();
        result
    }
}

struct FindWin {
    pid: u32,
    best: HWND,
    area: i64,
}

unsafe extern "system" fn enum_cb(hwnd: HWND, lp: LPARAM) -> i32 {
    let f = &mut *(lp as *mut FindWin);
    let mut pid = 0u32;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid != f.pid {
        return 1;
    }
    if IsWindowVisible(hwnd) == 0 {
        return 1;
    }
    if !GetWindow(hwnd, GW_OWNER).is_null() {
        return 1;
    }
    let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    if GetWindowRect(hwnd, &mut r) == 0 {
        return 1;
    }
    let area = (r.right - r.left) as i64 * (r.bottom - r.top) as i64;
    if area > f.area {
        f.area = area;
        f.best = hwnd;
    }
    1
}

pub fn find_window(pid: u32, timeout: Duration) -> Option<HWND> {
    let deadline = Instant::now() + timeout;
    loop {
        let mut f = FindWin { pid, best: std::ptr::null_mut(), area: 0 };
        unsafe {
            EnumWindows(Some(enum_cb), &mut f as *mut FindWin as LPARAM);
        }
        if !f.best.is_null() {
            return Some(f.best);
        }
        if Instant::now() >= deadline {
            return None;
        }
        std::thread::sleep(Duration::from_millis(40));
    }
}

pub fn post_close_to_pid(pid: u32) -> bool {
    match find_window(pid, Duration::from_millis(400)) {
        Some(h) => unsafe { PostMessageW(h, WM_CLOSE, 0, 0) != 0 },
        None => false,
    }
}

/// Send CTRL_BREAK_EVENT to a console child created with CREATE_NEW_PROCESS_GROUP.
pub fn console_break(pid: u32) -> bool {
    unsafe {
        FreeConsole();
        if AttachConsole(pid) == 0 {
            return false;
        }
        SetConsoleCtrlHandler(None, 1);
        let ok = GenerateConsoleCtrlEvent(1, pid) != 0;
        std::thread::sleep(Duration::from_millis(60));
        FreeConsole();
        ok
    }
}

/// Focus the scrcpy window and inject Alt+Right (rotate display one step).
pub fn rotate_window(pid: u32) -> bool {
    let Some(h) = find_window(pid, Duration::from_millis(300)) else {
        return false;
    };
    unsafe {
        if GetForegroundWindow() != h {
            SetForegroundWindow(h);
            std::thread::sleep(Duration::from_millis(60));
        }
        if GetForegroundWindow() != h {
            return false;
        }
    }
    // Send with real scan codes: SDL maps scan code + EXTENDED flag to
    // SDLK_RIGHT; a bare virtual key without the extended flag is missed.
    const EXTENDED: u32 = 0x0001;
    let mut ok = send_key(VK_MENU, 0x38, 0);
    std::thread::sleep(Duration::from_millis(50));
    ok &= send_key(VK_RIGHT, 0x4D, EXTENDED);
    std::thread::sleep(Duration::from_millis(50));
    ok &= send_key(VK_RIGHT, 0x4D, EXTENDED | KEYEVENTF_KEYUP);
    std::thread::sleep(Duration::from_millis(50));
    ok &= send_key(VK_MENU, 0x38, KEYEVENTF_KEYUP);
    ok
}

fn send_key(vk: u16, scan: u16, flags: u32) -> bool {
    let input = INPUT {
        kind: 1,
        u: InputUnion {
            ki: KEYBDINPUT {
                w_vk: vk,
                w_scan: scan,
                dw_flags: flags,
                time: 0,
                dw_extra_info: 0,
            },
        },
    };
    unsafe { SendInput(1, &input, size_of::<INPUT>() as i32) == 1 }
}

/// Return the current foreground window handle (used as dialog owner).
pub fn foreground_window() -> HWND {
    unsafe { GetForegroundWindow() }
}

// ------------------------------------------------------------------ toolbar

const TIMER_ID: usize = 1;
const BAR_H: f32 = 32.0;
const BTN_W: f32 = 46.0;
const BTN_COUNT: i32 = 5;

/// Logical horizontal span of right-aligned caption button `idx`
/// (0 rotate, 1 screenshot, 2 record, 3 minimize, 4 close).
fn btn_span(idx: i32, lw: f32) -> (f32, f32) {
    let x0 = lw - (BTN_COUNT - idx) as f32 * BTN_W;
    (x0, x0 + BTN_W)
}

/// 0..=4 button, 9 title/drag area, -1 elsewhere.
fn hit_test(scale: f32, lw: f32, mx: i32, my: i32) -> i32 {
    let lx = mx as f32 / scale;
    let ly = my as f32 / scale;
    if lx < 0.0 || ly < 0.0 || lx >= lw || ly >= BAR_H {
        return -1;
    }
    for i in 0..BTN_COUNT {
        let (a, b) = btn_span(i, lw);
        if lx >= a && lx < b {
            return i;
        }
    }
    9
}

struct Bar {
    owner: HWND,
    tx: Sender<AppMsg>,
    ctx: egui::Context,
    flags: Arc<AtomicU8>,
    scale: f32,
    dark: bool,
    hover: i32,
    last_flags: u8,
    dragging: bool,
    drag_off_x: i32,
    drag_off_y: i32,
    cur_w: i32,
    cur_h: i32,
    last_x: i32,
    last_y: i32,
    visible: bool,
    title: Vec<u16>,
}

fn client_h(scale: f32) -> i32 {
    px(BAR_H * scale)
}

/// Title bar sits right above the scrcpy window: same x/width, bottom touches it.
fn bar_pos(owner_rect: &RECT, h: i32) -> (i32, i32) {
    (owner_rect.left, owner_rect.top - h)
}

unsafe fn apply_region(hwnd: HWND, w: i32, h: i32, scale: f32) {
    // Round only the top corners: extend the rounded rect below the visible
    // area so the bottom corners fall outside the window.
    let r = px(8.0 * scale).max(4);
    let rgn = CreateRoundRectRgn(0, 0, w + 1, h + r + 1, r * 2, r * 2);
    if !rgn.is_null() {
        SetWindowRgn(hwnd, rgn, 1);
    }
}

unsafe fn state(hwnd: HWND) -> *mut Bar {
    GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Bar
}

static CLASS_REGISTERED: AtomicBool = AtomicBool::new(false);

unsafe fn ensure_class(hinst: HINSTANCE) {
    if CLASS_REGISTERED.load(Ordering::Relaxed) {
        return;
    }
    let name = wide("ScrcpyLauncherBar");
    let wc = WNDCLASSEXW {
        cb_size: size_of::<WNDCLASSEXW>() as u32,
        style: 0,
        lpfn_wnd_proc: Some(bar_proc),
        cb_cls_extra: 0,
        cb_wnd_extra: 0,
        h_instance: hinst,
        h_icon: std::ptr::null_mut(),
        h_cursor: LoadCursorW(std::ptr::null_mut(), 32512 as *const u16),
        hbr_background: std::ptr::null_mut(),
        lpsz_menu_name: std::ptr::null(),
        lpsz_class_name: name.as_ptr(),
        h_icon_sm: std::ptr::null_mut(),
    };
    RegisterClassExW(&wc);
    CLASS_REGISTERED.store(true, Ordering::Relaxed);
}

pub fn spawn_toolbar(
    pid: u32,
    tx: Sender<AppMsg>,
    ctx: egui::Context,
    flags: Arc<AtomicU8>,
    scale: f32,
    dark: bool,
) {
    let scale = if scale.is_finite() && scale >= 1.0 { scale } else { 1.0 };
    std::thread::spawn(move || unsafe {
        run_toolbar(pid, tx, ctx, flags, scale, dark);
    });
}

unsafe fn run_toolbar(
    pid: u32,
    tx: Sender<AppMsg>,
    ctx: egui::Context,
    flags: Arc<AtomicU8>,
    scale: f32,
    dark: bool,
) {
    // Wait for the scrcpy window to appear (startup takes ~0.5-3 s).
    let Some(owner) = find_window(pid, Duration::from_millis(9000)) else {
        let _ = tx.send(AppMsg::ToolbarUnavailable);
        ctx.request_repaint();
        return;
    };
    let hinst = GetModuleHandleW(std::ptr::null());
    ensure_class(hinst);
    let h = client_h(scale);
    let mut or = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    GetWindowRect(owner, &mut or);
    let w = (or.right - or.left).max(120);
    let (x, y) = bar_pos(&or, h);

    // Window title shown on the left, like a native title bar.
    let mut title_buf = [0u16; 256];
    let n = GetWindowTextW(owner, title_buf.as_mut_ptr(), 256).max(0) as usize;
    let mut title: Vec<u16> = title_buf[..n.min(256)].to_vec();
    if title.is_empty() {
        title = wide("scrcpy");
    }

    let bar = Box::into_raw(Box::new(Bar {
        owner,
        tx,
        ctx,
        flags,
        scale,
        dark,
        hover: -1,
        last_flags: 0xFF,
        dragging: false,
        drag_off_x: 0,
        drag_off_y: 0,
        cur_w: w,
        cur_h: h,
        last_x: x,
        last_y: y,
        visible: false,
        title,
    }));
    let class = wide("ScrcpyLauncherBar");
    let wnd_title = wide("Scrcpy Launcher Bar");
    let hwnd = CreateWindowExW(
        0x0000_0080, // WS_EX_TOOLWINDOW
        class.as_ptr(),
        wnd_title.as_ptr(),
        0x8000_0000, // WS_POPUP
        x,
        y,
        w,
        h,
        owner,
        std::ptr::null_mut(),
        hinst,
        bar as *mut c_void,
    );
    if hwnd.is_null() {
        drop(Box::from_raw(bar));
        return;
    }
    apply_region(hwnd, w, h, scale);
    ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    SetTimer(hwnd, TIMER_ID, 100, std::ptr::null());
    on_timer(hwnd);

    let mut msg: MSG = std::mem::zeroed();
    while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
}

unsafe extern "system" fn bar_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_NCCREATE => {
            let p = *(lp as *const *mut c_void);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, p as isize);
            1
        }
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            if !state(hwnd).is_null() {
                paint(hwnd, hdc);
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_TIMER => {
            if wp == TIMER_ID {
                on_timer(hwnd);
            }
            0
        }
        WM_MOUSEMOVE => {
            on_mouse_move(hwnd, lp);
            0
        }
        WM_MOUSELEAVE => {
            let b = state(hwnd);
            if !b.is_null() && !(*b).dragging && (*b).hover != -1 {
                (*b).hover = -1;
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_LBUTTONDOWN => {
            on_lbutton_down(hwnd, lp);
            0
        }
        WM_LBUTTONUP | WM_CAPTURECHANGED => {
            let b = state(hwnd);
            if !b.is_null() && (*b).dragging {
                (*b).dragging = false;
                ReleaseCapture();
                (*b).hover = -1;
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_ID);
            let b = state(hwnd);
            if !b.is_null() {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                let bar = Box::from_raw(b);
                drop(bar);
            }
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe fn on_timer(hwnd: HWND) {
    let b = state(hwnd);
    if b.is_null() {
        return;
    }
    let b = &mut *b;
    if IsWindow(b.owner) == 0 {
        DestroyWindow(hwnd);
        return;
    }
    let flags = b.flags.load(Ordering::Relaxed);
    if flags != b.last_flags {
        b.last_flags = flags;
        InvalidateRect(hwnd, std::ptr::null(), 0);
    }
    if b.dragging {
        return;
    }
    if IsIconic(b.owner) != 0 || IsWindowVisible(b.owner) == 0 {
        if b.visible {
            ShowWindow(hwnd, SW_HIDE);
            b.visible = false;
        }
        return;
    }
    let mut or = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    if GetWindowRect(b.owner, &mut or) == 0 {
        return;
    }
    let target_w = (or.right - or.left).max(120);
    let target_h = client_h(b.scale);
    let (x, y) = bar_pos(&or, target_h);
    let size_changed = target_w != b.cur_w || target_h != b.cur_h;
    if !b.visible || size_changed || x != b.last_x || y != b.last_y {
        b.last_x = x;
        b.last_y = y;
        b.cur_w = target_w;
        b.cur_h = target_h;
        SetWindowPos(
            hwnd,
            std::ptr::null_mut(), // HWND_TOP
            x,
            y,
            target_w,
            target_h,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        if size_changed {
            apply_region(hwnd, target_w, target_h, b.scale);
        }
        b.visible = true;
    }
}

unsafe fn send_action(b: &Bar, act: ToolbarAction) {
    let _ = b.tx.send(AppMsg::Toolbar(act));
    b.ctx.request_repaint();
}

unsafe fn on_lbutton_down(hwnd: HWND, lp: LPARAM) {
    let b = &mut *state(hwnd);
    let mx = (lp & 0xffff) as i16 as i32;
    let my = ((lp >> 16) & 0xffff) as i16 as i32;
    let lw = b.cur_w as f32 / b.scale;
    let region = hit_test(b.scale, lw, mx, my);
    match region {
        9 => {
            // Drag the whole scrcpy window from the title area.
            let mut pt = POINT { x: 0, y: 0 };
            GetCursorPos(&mut pt);
            let mut or = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            GetWindowRect(b.owner, &mut or);
            b.dragging = true;
            b.drag_off_x = pt.x - or.left;
            b.drag_off_y = pt.y - or.top;
            b.hover = -1;
            InvalidateRect(hwnd, std::ptr::null(), 0);
            SetCapture(hwnd);
        }
        0 => send_action(b, ToolbarAction::Rotate),
        1 => send_action(b, ToolbarAction::Screenshot),
        2 => send_action(b, ToolbarAction::ToggleRecord),
        3 => {
            ShowWindow(b.owner, SW_MINIMIZE);
        }
        4 => send_action(b, ToolbarAction::Stop),
        _ => {}
    }
}

unsafe fn on_mouse_move(hwnd: HWND, lp: LPARAM) {
    let b = &mut *state(hwnd);
    if b.dragging {
        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        let nx = pt.x - b.drag_off_x;
        let ny = pt.y - b.drag_off_y;
        SetWindowPos(
            b.owner,
            std::ptr::null_mut(),
            nx,
            ny,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
        let mut or = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        GetWindowRect(b.owner, &mut or);
        let (x, y) = bar_pos(&or, b.cur_h);
        SetWindowPos(
            hwnd,
            std::ptr::null_mut(),
            x,
            y,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
        b.last_x = x;
        b.last_y = y;
        return;
    }
    let mx = (lp & 0xffff) as i16 as i32;
    let my = ((lp >> 16) & 0xffff) as i16 as i32;
    let lw = b.cur_w as f32 / b.scale;
    let r = hit_test(b.scale, lw, mx, my);
    let hover = if (0..BTN_COUNT).contains(&r) { r } else { -1 };
    if hover != b.hover {
        b.hover = hover;
        InvalidateRect(hwnd, std::ptr::null(), 0);
    }
    SetCursor(LoadCursorW(std::ptr::null_mut(), 32512 as *const u16));
    let mut tme = TRACKMOUSEEVENT {
        cb_size: size_of::<TRACKMOUSEEVENT>() as u32,
        dw_flags: 0x2, // TME_LEAVE
        hwnd_track: hwnd,
        dw_hover_time: 0,
    };
    TrackMouseEvent(&mut tme);
}

// ------------------------------------------------------------------ painting

unsafe fn fill_round(hdc: HDC, x0: i32, y0: i32, x1: i32, y1: i32, r: i32, color: u32) {
    let br = CreateSolidBrush(color);
    let old_p = SelectObject(hdc, GetStockObject(8)); // NULL_PEN
    let old_b = SelectObject(hdc, br);
    RoundRect(hdc, x0, y0, x1, y1, r, r);
    SelectObject(hdc, old_p);
    SelectObject(hdc, old_b);
    DeleteObject(br);
}

unsafe fn stroke_round(hdc: HDC, x0: i32, y0: i32, x1: i32, y1: i32, r: i32, color: u32, w: i32) {
    let pen = CreatePen(0, w, color);
    let old_p = SelectObject(hdc, pen);
    let old_b = SelectObject(hdc, GetStockObject(5)); // NULL_BRUSH
    RoundRect(hdc, x0, y0, x1, y1, r, r);
    SelectObject(hdc, old_p);
    SelectObject(hdc, old_b);
    DeleteObject(pen);
}

unsafe fn fill_rect(hdc: HDC, x0: i32, y0: i32, x1: i32, y1: i32, color: u32) {
    let br = CreateSolidBrush(color);
    let rc = RECT { left: x0, top: y0, right: x1, bottom: y1 };
    FillRect(hdc, &rc, br);
    DeleteObject(br);
}

unsafe fn fill_ellipse(hdc: HDC, x0: i32, y0: i32, x1: i32, y1: i32, color: u32) {
    let br = CreateSolidBrush(color);
    let old_p = SelectObject(hdc, GetStockObject(8));
    let old_b = SelectObject(hdc, br);
    Ellipse(hdc, x0, y0, x1, y1);
    SelectObject(hdc, old_p);
    SelectObject(hdc, old_b);
    DeleteObject(br);
}

unsafe fn stroke_ellipse(hdc: HDC, x0: i32, y0: i32, x1: i32, y1: i32, color: u32, w: i32) {
    let pen = CreatePen(0, w, color);
    let old_p = SelectObject(hdc, pen);
    let old_b = SelectObject(hdc, GetStockObject(5));
    Ellipse(hdc, x0, y0, x1, y1);
    SelectObject(hdc, old_p);
    SelectObject(hdc, old_b);
    DeleteObject(pen);
}

unsafe fn polyline(hdc: HDC, pts: &[POINT], color: u32, w: i32) {
    let pen = CreatePen(0, w, color);
    let old = SelectObject(hdc, pen);
    Polyline(hdc, pts.as_ptr(), pts.len() as i32);
    SelectObject(hdc, old);
    DeleteObject(pen);
}

unsafe fn polygon(hdc: HDC, pts: &[POINT], color: u32) {
    let br = CreateSolidBrush(color);
    let old_p = SelectObject(hdc, GetStockObject(8));
    let old_b = SelectObject(hdc, br);
    Polygon(hdc, pts.as_ptr(), pts.len() as i32);
    SelectObject(hdc, old_p);
    SelectObject(hdc, old_b);
    DeleteObject(br);
}

unsafe fn draw_icon(hdc: HDC, idx: i32, cx: f32, cy: f32, k: f32, col: u32, rec_on: bool) {
    let lw = (1.25 * k).round().max(1.0) as i32;
    let rp = |x: f32, y: f32| POINT {
        x: x.round() as i32,
        y: y.round() as i32,
    };
    match idx {
        0 => {
            // Rotate: circular arrow with a clean triangular head.
            let r = 5.1 * k;
            let a0 = (-40.0f32).to_radians();
            let a1 = 220.0f32.to_radians();
            let steps = 44;
            let mut pts = Vec::with_capacity(steps + 1);
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let a = a0 + (a1 - a0) * t;
                pts.push(POINT {
                    x: (cx + r * a.cos()).round() as i32,
                    y: (cy + r * a.sin()).round() as i32,
                });
            }
            polyline(hdc, &pts, col, lw);
            let dir = (-a1.sin(), a1.cos()); // tangent along increasing angle
            let nrm = (-dir.1, dir.0);
            let end = (cx + r * a1.cos(), cy + r * a1.sin());
            let len = 3.5 * k;
            let half = 2.35 * k;
            let tip = (end.0 + dir.0 * len, end.1 + dir.1 * len);
            let base = (end.0 - dir.0 * 0.2 * k, end.1 - dir.1 * 0.2 * k);
            polygon(
                hdc,
                &[
                    rp(tip.0, tip.1),
                    rp(base.0 + nrm.0 * half, base.1 + nrm.1 * half),
                    rp(base.0 - nrm.0 * half, base.1 - nrm.1 * half),
                ],
                col,
            );
        }
        1 => {
            // Camera: rounded body + top bump + lens ring.
            stroke_round(
                hdc,
                (cx - 6.4 * k).round() as i32,
                (cy - 2.3 * k).round() as i32,
                (cx + 6.4 * k).round() as i32,
                (cy + 5.5 * k).round() as i32,
                (2.2 * k).round() as i32,
                col,
                lw,
            );
            fill_round(
                hdc,
                (cx - 2.9 * k).round() as i32,
                (cy - 4.4 * k).round() as i32,
                (cx + 2.9 * k).round() as i32,
                (cy - 1.3 * k).round() as i32,
                (1.1 * k).round() as i32,
                col,
            );
            let lr = 2.3 * k;
            let ly = cy + 1.7 * k;
            stroke_ellipse(
                hdc,
                (cx - lr).round() as i32,
                (ly - lr).round() as i32,
                (cx + lr).round() as i32,
                (ly + lr).round() as i32,
                col,
                lw,
            );
        }
        2 => {
            let red = rgb(235, 64, 52);
            if rec_on {
                let r = 4.9 * k;
                fill_ellipse(
                    hdc,
                    (cx - r).round() as i32,
                    (cy - r).round() as i32,
                    (cx + r).round() as i32,
                    (cy + r).round() as i32,
                    red,
                );
            } else {
                let r = 4.6 * k;
                stroke_ellipse(
                    hdc,
                    (cx - r).round() as i32,
                    (cy - r).round() as i32,
                    (cx + r).round() as i32,
                    (cy + r).round() as i32,
                    red,
                    lw.max(1),
                );
            }
        }
        3 => {
            // Minimize: thin horizontal line.
            let t = (1.0 * k).round().max(1.0) as i32;
            let y0 = (cy - t as f32 / 2.0).round() as i32;
            fill_rect(
                hdc,
                (cx - 5.0 * k).round() as i32,
                y0,
                (cx + 5.0 * k).round() as i32,
                y0 + t,
                col,
            );
        }
        _ => {
            let d = 4.7 * k;
            polyline(
                hdc,
                &[rp(cx - d, cy - d), rp(cx + d, cy + d)],
                col,
                lw,
            );
            polyline(
                hdc,
                &[rp(cx + d, cy - d), rp(cx - d, cy + d)],
                col,
                lw,
            );
        }
    }
}

unsafe fn paint(hwnd: HWND, hdc: HDC) {
    let b = &*state(hwnd);
    let (w, h) = (b.cur_w.max(1), b.cur_h.max(1));
    let s = b.scale;
    // Render at 4x then downscale with HALFTONE: GDI has no anti-aliasing,
    // so supersampling is what makes the icons and title text look crisp.
    const SS: i32 = 4;
    let k = s * SS as f32;
    let sw = w * SS;
    let sh = h * SS;
    let lw = w as f32 / s;
    let mem = CreateCompatibleDC(hdc);
    let bmp = CreateCompatibleBitmap(hdc, sw, sh);
    let old = SelectObject(mem, bmp);

    // Native title bar colors.
    let bg = if b.dark { rgb(32, 32, 32) } else { rgb(243, 243, 243) };
    let fg = if b.dark { rgb(255, 255, 255) } else { rgb(0, 0, 0) };
    let hover_bg = if b.dark { rgb(58, 58, 58) } else { rgb(225, 225, 225) };
    let close_bg = rgb(196, 43, 28);
    let close_fg = rgb(255, 255, 255);

    // Rounded top corners: same trick as the window region (extend below).
    let r = px(8.0 * k).max(4);
    fill_round(mem, 0, 0, sw + 1, sh + r + 1, r * 2, bg);

    // Hover highlight: full-height caption-button fill like a native title bar.
    if (0..BTN_COUNT).contains(&b.hover) {
        let (a, c) = btn_span(b.hover, lw);
        let col = if b.hover == 4 { close_bg } else { hover_bg };
        fill_rect(mem, px(a * k), 0, px(c * k), sh + 1, col);
    }

    // Title text (left).
    let title_end = (lw - BTN_COUNT as f32 * BTN_W - 8.0).max(20.0);
    if title_end > 30.0 {
        let face = wide("Segoe UI");
        let font = CreateFontW(
            -px(12.0 * k),
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            1,
            0,
            0,
            4, // ANTIALIASED_QUALITY (clearer once downscaled than ClearType fringes)
            0,
            face.as_ptr(),
        );
        if !font.is_null() {
            let old_font = SelectObject(mem, font);
            let old_mode = SetBkMode(mem, 1); // TRANSPARENT
            SetTextColor(mem, fg);
            let mut rc = RECT {
                left: px(14.0 * k),
                top: 0,
                right: px(title_end * k),
                bottom: sh,
            };
            // DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX
            DrawTextW(
                mem,
                b.title.as_ptr(),
                b.title.len() as i32,
                &mut rc,
                0x0000 | 0x0004 | 0x0020 | 0x8000 | 0x0800,
            );
            SetBkMode(mem, old_mode);
            SelectObject(mem, old_font);
            DeleteObject(font);
        }
    }

    let rec_on = b.flags.load(Ordering::Relaxed) & 1 != 0;
    for i in 0..BTN_COUNT {
        let (a, c) = btn_span(i, lw);
        let cx = (a + c) * 0.5 * k;
        let cy = BAR_H * 0.5 * k;
        let col = if i == 4 && b.hover == 4 { close_fg } else { fg };
        draw_icon(mem, i, cx, cy, k, col, rec_on);
    }

    SetStretchBltMode(hdc, 4); // HALFTONE
    SetBrushOrgEx(hdc, 0, 0, std::ptr::null_mut());
    StretchBlt(hdc, 0, 0, w, h, mem, 0, 0, sw, sh, 0x00CC_0020);

    SelectObject(mem, old);
    DeleteObject(bmp);
    DeleteDC(mem);
}
