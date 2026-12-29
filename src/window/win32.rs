//! Minimal Windows SDK declarations for the native window. Handles are pointer-sized.
use std::ffi::c_void;

pub const STD_OUTPUT_HANDLE: u32 = -11_i32 as u32;
pub const STD_ERROR_HANDLE: u32 = -12_i32 as u32;
pub const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
pub const PER_MONITOR_AWARE_V2: isize = -4;
pub const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
pub const DWMWCP_ROUND: u32 = 2;
pub const DWMWA_BORDER_COLOR: u32 = 34;
pub const WS_POPUP: u32 = 0x80000000;
pub const WS_CLIPCHILDREN: u32 = 0x02000000;
pub const WS_CHILD: u32 = 0x40000000;
pub const ES_AUTOHSCROLL: u32 = 0x0080;
pub const SW_HIDE: i32 = 0;
pub const SW_SHOW: i32 = 5;
pub const WS_SYSMENU: u32 = 0x00080000;
pub const WS_MINIMIZEBOX: u32 = 0x00020000;
pub const WS_MAXIMIZEBOX: u32 = 0x00010000;
pub const SPI_GETWORKAREA: u32 = 0x0030;
pub const SW_SHOWNORMAL: i32 = 1;
pub const IDC_ARROW: *const u16 = 32512 as *const u16;
pub const IDC_HAND: *const u16 = 32649 as *const u16;
pub const WM_SETCURSOR: u32 = 0x0020;
pub const WM_LBUTTONDOWN: u32 = 0x0201;
pub const WM_MOUSEMOVE: u32 = 0x0200;
pub const WM_NCMOUSEMOVE: u32 = 0x00a0;
pub const WM_SIZE: u32 = 5;
pub const WM_CTLCOLOREDIT: u32 = 0x0133;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const VK_ESCAPE: usize = 0x1b;
pub const WM_SETFONT: u32 = 0x0030;
pub const DT_SINGLELINE: u32 = 0x0020;
pub const DT_VCENTER: u32 = 0x0004;
pub const VK_RETURN: usize = 0x0d;
pub const WM_COMMAND: u32 = 0x0111;
pub const EN_CHANGE: usize = 0x0300;
pub const EM_SETSEL: u32 = 0x00b1;
pub const HTCLIENT: isize = 1;
pub const WM_DESTROY: u32 = 2;
pub const WM_PAINT: u32 = 0x000f;
pub const WM_TIMER: u32 = 0x0113;
pub const TRANSPARENT: i32 = 1;
pub const BPBF_COMPATIBLEBITMAP: u32 = 0;
pub const WM_ERASEBKGND: u32 = 0x0014;
pub const DC_BRUSH: i32 = 18;
pub const WM_NCHITTEST: u32 = 0x0084;
pub const HTCAPTION: isize = 2;
pub const HTLEFT: isize = 10;
pub const HTRIGHT: isize = 11;
pub const HTTOP: isize = 12;
pub const HTTOPLEFT: isize = 13;
pub const HTTOPRIGHT: isize = 14;
pub const HTBOTTOM: isize = 15;
pub const HTBOTTOMLEFT: isize = 16;
pub const HTBOTTOMRIGHT: isize = 17;

#[repr(C)]
#[derive(Default)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
#[derive(Default)]
pub struct Paint {
    dc: isize,
    erase: i32,
    pub area: Rect,
    restore: i32,
    update: i32,
    reserved: [u8; 32],
}

#[repr(C)]
pub struct WindowClass {
    pub style: u32,
    pub procedure: unsafe extern "system" fn(isize, u32, usize, isize) -> isize,
    pub class_extra: i32,
    pub window_extra: i32,
    pub instance: isize,
    pub icon: isize,
    pub cursor: isize,
    pub background: isize,
    pub menu: *const u16,
    pub name: *const u16,
}

#[repr(C)]
#[derive(Default)]
pub struct Message {
    pub window: isize,
    pub id: u32,
    pub wparam: usize,
    lparam: isize,
    time: u32,
    point: [i32; 2],
}

#[link(name = "uxtheme")]
unsafe extern "system" {
    pub fn BufferedPaintInit() -> i32;
    pub fn BufferedPaintUnInit() -> i32;
    pub fn BeginBufferedPaint(
        target: isize,
        rect: *const Rect,
        format: u32,
        params: *const c_void,
        dc: *mut isize,
    ) -> isize;
    pub fn EndBufferedPaint(buffer: isize, update: i32) -> i32;
}

#[link(name = "dwmapi")]
unsafe extern "system" {
    pub fn DwmExtendFrameIntoClientArea(hwnd: isize, margins: *const [i32; 4]) -> i32;
    pub fn DwmSetWindowAttribute(hwnd: isize, attribute: u32, value: *const u32, size: u32) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    pub fn GetModuleHandleW(name: *const u16) -> isize;
    pub fn AttachConsole(pid: u32) -> i32;
    pub fn GetStdHandle(kind: u32) -> isize;
}

#[link(name = "user32")]
unsafe extern "system" {
    pub fn SetProcessDpiAwarenessContext(context: isize) -> i32;
    pub fn GetDpiForWindow(hwnd: isize) -> u32;
    pub fn GetWindowRect(hwnd: isize, rect: *mut Rect) -> i32;
    pub fn GetClientRect(hwnd: isize, rect: *mut Rect) -> i32;
    pub fn BeginPaint(hwnd: isize, paint: *mut Paint) -> isize;
    pub fn EndPaint(hwnd: isize, paint: *const Paint) -> i32;
    pub fn SetTimer(hwnd: isize, id: usize, milliseconds: u32, callback: *const c_void) -> usize;
    pub fn IsIconic(hwnd: isize) -> i32;
    pub fn InvalidateRect(hwnd: isize, rect: *const Rect, erase: i32) -> i32;
    pub fn FillRect(dc: isize, rect: *const Rect, brush: isize) -> i32;
    pub fn IsZoomed(hwnd: isize) -> i32;
    pub fn SystemParametersInfoW(action: u32, param: u32, rect: *mut Rect, flags: u32) -> i32;
    pub fn RegisterClassW(class: *const WindowClass) -> u16;
    pub fn LoadCursorW(instance: isize, name: *const u16) -> isize;
    pub fn SetCursor(cursor: isize) -> isize;
    pub fn GetWindowTextLengthW(hwnd: isize) -> i32;
    pub fn GetWindowTextW(hwnd: isize, text: *mut u16, count: i32) -> i32;
    pub fn SetFocus(hwnd: isize) -> isize;
    pub fn MoveWindow(hwnd: isize, x: i32, y: i32, w: i32, h: i32, redraw: i32) -> i32;
    pub fn SendMessageW(hwnd: isize, msg: u32, wp: usize, lp: isize) -> isize;
    pub fn DrawTextW(dc: isize, text: *const u16, count: i32, rect: *mut Rect, format: u32) -> i32;
    pub fn CreateWindowExW(
        ex: u32,
        class: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: isize,
        menu: isize,
        instance: isize,
        data: *const c_void,
    ) -> isize;
    pub fn ShowWindow(hwnd: isize, command: i32) -> i32;
    pub fn GetMessageW(msg: *mut Message, hwnd: isize, min: u32, max: u32) -> i32;
    pub fn TranslateMessage(msg: *const Message) -> i32;
    pub fn DispatchMessageW(msg: *const Message) -> isize;
    pub fn DefWindowProcW(hwnd: isize, msg: u32, wp: usize, lp: isize) -> isize;
    pub fn PostQuitMessage(code: i32);
}

#[link(name = "gdi32")]
unsafe extern "system" {
    pub fn SetPixelV(dc: isize, x: i32, y: i32, color: u32) -> i32;
    pub fn SetBkColor(dc: isize, color: u32) -> u32;

    pub fn CreateFontW(
        height: i32,
        width: i32,
        angle: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike: u32,
        charset: u32,
        output: u32,
        clip: u32,
        quality: u32,
        pitch: u32,
        name: *const u16,
    ) -> isize;
    pub fn SelectObject(dc: isize, object: isize) -> isize;
    pub fn DeleteObject(object: isize) -> i32;
    pub fn SetBkMode(dc: isize, mode: i32) -> i32;
    pub fn SetTextColor(dc: isize, color: u32) -> u32;
    pub fn TextOutW(dc: isize, x: i32, y: i32, text: *const u16, count: i32) -> i32;
    pub fn IntersectClipRect(dc: isize, left: i32, top: i32, right: i32, bottom: i32) -> i32;
    pub fn GetStockObject(index: i32) -> isize;
    pub fn SetDCBrushColor(dc: isize, color: u32) -> u32;
}
