use icons::Row;
use std::cell::Cell;
use std::io;
use std::ptr::null;
use std::time::Instant;
use win32::*;

mod icons;
mod sky;
mod win32;

thread_local! {
    static PANEL: Cell<icons::Sidebar> = Cell::default();
    static UI_FONT: Cell<isize> = const { Cell::new(0) };
    static DRAFT: Cell<isize> = const { Cell::new(0) };
    static DRAFT_OPEN: Cell<bool> = const { Cell::new(false) };
    static SEARCH: Cell<isize> = const { Cell::new(0) };
}

const WIDTH: i32 = 1165;
const HEIGHT: i32 = 744;
const SIDEBAR_WIDTH: i32 = 300;

const BACKGROUND: u32 = rgb(0x11, 0x10, 0x14);
const SIDEBAR: u32 = rgb(0x15, 0x14, 0x19);
const SIDEBAR_DIVIDER: u32 = rgb(0x29, 0x26, 0x30);
const WINDOW_OUTLINE: u32 = rgb(0x40, 0x3b, 0x49);

// Both GDI and DWM expect a Windows COLORREF with red in the low byte.
const fn rgb(red: u8, green: u8, blue: u8) -> u32 {
    red as u32 | (green as u32) << 8 | (blue as u32) << 16
}

pub fn attach_console() {
    // A GUI executable has no console by default. Preserve redirected output.
    unsafe {
        if GetStdHandle(STD_OUTPUT_HANDLE) == 0 && GetStdHandle(STD_ERROR_HANDLE) == 0 {
            AttachConsole(ATTACH_PARENT_PROCESS);
        }
    }
}

pub fn open() -> io::Result<()> {
    let title: Vec<u16> = "Sirius\0".encode_utf16().collect();
    // The title lives through the message loop. All handles belong to this UI thread.
    unsafe {
        if SetProcessDpiAwarenessContext(PER_MONITOR_AWARE_V2) == 0 {
            return Err(io::Error::last_os_error());
        }
        let class = WindowClass {
            procedure: window_proc,
            instance: GetModuleHandleW(null()),
            cursor: LoadCursorW(0, IDC_ARROW),
            name: title.as_ptr(),
            style: 0,
            class_extra: 0,
            window_extra: 0,
            icon: 0,
            background: 0,
            menu: null(),
        };
        if RegisterClassW(&class) == 0 {
            return Err(io::Error::last_os_error());
        }

        // Use a popup with no native caption or resize frame.
        let style = WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_CLIPCHILDREN;
        let mut work = Rect::default();
        if SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut work, 0) == 0 {
            return Err(io::Error::last_os_error());
        }
        let x = work.left + ((work.right - work.left - WIDTH) / 2).max(0);
        let y = work.top + ((work.bottom - work.top - HEIGHT) / 2).max(0);
        let hwnd = CreateWindowExW(
            0,
            class.name,
            title.as_ptr(),
            style,
            x,
            y,
            WIDTH,
            HEIGHT,
            0,
            0,
            class.instance,
            null(),
        );
        if hwnd == 0 {
            return Err(io::Error::last_os_error());
        }
        // A one-pixel DWM margin lets Windows cast its shadow without a title bar.
        DwmExtendFrameIntoClientArea(hwnd, &[1; 4]);
        // Let Windows draw the thin outline along the rounded corners.
        for (attribute, value) in [
            (DWMWA_BORDER_COLOR, WINDOW_OUTLINE),
            (DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND),
        ] {
            DwmSetWindowAttribute(hwnd, attribute, &value, size_of::<u32>() as u32);
        }
        if SetTimer(hwnd, 1, 33, null()) == 0 {
            return Err(io::Error::last_os_error());
        }
        let face: Vec<_> = "Segoe UI\0".encode_utf16().collect();
        UI_FONT.set(CreateFontW(
            -14,
            0,
            0,
            0,
            500,
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            face.as_ptr(),
        ));
        BufferedPaintInit();
        ShowWindow(hwnd, SW_SHOWNORMAL);
        let mut message = Message::default();
        let result = loop {
            match GetMessageW(&mut message, 0, 0, 0) {
                -1 => break Err(io::Error::last_os_error()),
                0 => break Ok(()),
                _ => {
                    if message.id == WM_KEYDOWN && message.window == SEARCH.get() {
                        match message.wparam {
                            VK_ESCAPE => {
                                close_search(hwnd);
                                continue;
                            }
                            VK_RETURN => {
                                if search_matches() == Some(true) {
                                    close_search(hwnd);
                                    open_draft(hwnd);
                                }
                                continue;
                            }
                            _ => {}
                        }
                    }
                    if message.id == WM_KEYDOWN
                        && message.wparam == VK_ESCAPE
                        && message.window == DRAFT.get()
                    {
                        DRAFT_OPEN.set(false);
                        ShowWindow(message.window, SW_HIDE);
                        SetFocus(hwnd);
                        continue;
                    }
                    TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
        };
        BufferedPaintUnInit();
        DeleteObject(UI_FONT.replace(0));
        result
    }
}

fn hit_test(rect: &Rect, position: isize, edge: i32) -> isize {
    // WM_NCHITTEST packs signed screen coordinates, including on secondary monitors.
    let x = position as i16 as i32;
    let y = (position >> 16) as i16 as i32;
    let left = x < rect.left + edge;
    let right = x >= rect.right - edge;
    let top = y < rect.top + edge;
    let bottom = y >= rect.bottom - edge;
    match (left, right, top, bottom) {
        (true, _, true, _) => HTTOPLEFT,
        (_, true, true, _) => HTTOPRIGHT,
        (true, _, _, true) => HTBOTTOMLEFT,
        (_, true, _, true) => HTBOTTOMRIGHT,
        (true, _, _, _) => HTLEFT,
        (_, true, _, _) => HTRIGHT,
        (_, _, true, _) => HTTOP,
        (_, _, _, true) => HTBOTTOM,
        _ => HTCAPTION,
    }
}

fn draft_bounds(area: &Rect) -> Option<Rect> {
    let start = PANEL.get().width();
    let width = (area.right - start - 48).min(580);
    if width < 100 || area.bottom < 96 {
        return None;
    }
    let left = start + (area.right - start - width) / 2;
    Some(Rect {
        left,
        right: left + width,
        top: area.bottom - 70,
        bottom: area.bottom - 26,
    })
}

unsafe fn position_draft(hwnd: isize) {
    if !DRAFT_OPEN.get() {
        return;
    }
    unsafe {
        let mut area = Rect::default();
        GetClientRect(hwnd, &mut area);
        let edit = DRAFT.get();
        if let Some(bounds) = draft_bounds(&area) {
            MoveWindow(
                edit,
                bounds.left + 14,
                bounds.top + 13,
                bounds.right - bounds.left - 28,
                19,
                1,
            );
            ShowWindow(edit, SW_SHOW);
        } else {
            ShowWindow(edit, SW_HIDE);
        }
    }
}

unsafe fn edit_control(hwnd: isize, slot: &'static std::thread::LocalKey<Cell<isize>>) -> isize {
    unsafe {
        if slot.get() == 0 {
            let class: Vec<_> = "EDIT\0".encode_utf16().collect();
            let edit = CreateWindowExW(
                0,
                class.as_ptr(),
                null(),
                WS_CHILD | ES_AUTOHSCROLL,
                0,
                0,
                0,
                0,
                hwnd,
                0,
                GetModuleHandleW(null()),
                null(),
            );
            if edit == 0 {
                return 0;
            }
            SendMessageW(edit, WM_SETFONT, UI_FONT.get() as usize, 0);
            slot.set(edit);
        }
        slot.get()
    }
}

// Keep unsent text when the field is dismissed or reopened.
unsafe fn open_draft(hwnd: isize) {
    unsafe {
        if edit_control(hwnd, &DRAFT) == 0 {
            return;
        }
        DRAFT_OPEN.set(true);
        position_draft(hwnd);
        SetFocus(DRAFT.get());
    }
}

unsafe fn open_search(hwnd: isize) {
    unsafe {
        let edit = edit_control(hwnd, &SEARCH);
        if edit == 0 {
            return;
        }
        let mut panel = PANEL.get();
        panel.collapsed = false;
        panel.searching = true;
        panel.hovering = None;
        PANEL.set(panel);
        position_draft(hwnd);
        let row = panel.row(Row::Search);
        MoveWindow(edit, 45, row.top + 8, row.right - 58, 19, 1);
        ShowWindow(edit, SW_SHOW);
        SetFocus(edit);
        SendMessageW(edit, EM_SETSEL, 0, -1);
        InvalidateRect(hwnd, null(), 0);
    }
}

unsafe fn close_search(hwnd: isize) {
    let mut panel = PANEL.get();
    if panel.searching {
        panel.searching = false;
        PANEL.set(panel);
        unsafe {
            ShowWindow(SEARCH.get(), SW_HIDE);
            SetFocus(hwnd);
            InvalidateRect(hwnd, null(), 0);
        }
    }
}

fn search_matches() -> Option<bool> {
    fn text(edit: isize) -> String {
        if edit == 0 {
            return String::new();
        }
        unsafe {
            let size = GetWindowTextLengthW(edit) + 1;
            let mut buf = vec![0; size as usize];
            let length = GetWindowTextW(edit, buf.as_mut_ptr(), size);
            String::from_utf16_lossy(&buf[..length as usize]).to_lowercase()
        }
    }
    let query = text(SEARCH.get());
    let query = query.trim();
    (!query.is_empty()).then(|| text(DRAFT.get()).contains(query))
}

// Only the sky is double-buffered. Its clipping rectangle keeps stars off the sidebar.
unsafe fn paint_window(hwnd: isize, target: isize, dirty: &Rect) {
    thread_local! {
        static START: Instant = Instant::now();
    }
    unsafe {
        let mut area = Rect::default();
        if GetClientRect(hwnd, &mut area) == 0 || area.bottom == 0 {
            return;
        }
        let brush = GetStockObject(DC_BRUSH);
        let previous = SetDCBrushColor(target, SIDEBAR);
        let panel = PANEL.get();
        let split = panel.width().min(area.right);
        let sidebar = Rect {
            right: split,
            ..area
        };
        FillRect(target, &sidebar, brush);
        if dirty.left < split && dirty.top < panel.row(Row::Search).bottom {
            panel.draw_header(target);
        }
        if dirty.left < split
            && panel.searching
            && let Some(found) = search_matches()
        {
            let status = if found {
                "Draft found · Enter to open"
            } else {
                "No matches"
            };
            icons::draw_label(
                target,
                Rect {
                    left: 20,
                    top: 132,
                    right: split - 9,
                    bottom: 160,
                },
                status,
                rgb(0xb2, 0xaa, 0xc0),
            );
        }
        let divider = Rect {
            left: split - 1,
            ..sidebar
        };
        SetDCBrushColor(target, SIDEBAR_DIVIDER);
        FillRect(target, &divider, brush);
        SetDCBrushColor(target, previous);
        if area.right <= panel.width() || dirty.right <= split {
            return;
        }

        area.left = split;
        let mut dc = 0;
        let buffer = BeginBufferedPaint(target, &area, BPBF_COMPATIBLEBITMAP, null(), &mut dc);
        if buffer == 0 {
            dc = target;
        }
        IntersectClipRect(dc, area.left, 0, area.right, area.bottom);
        SetDCBrushColor(dc, BACKGROUND);
        FillRect(dc, &area, brush);
        let elapsed = START.with(|start| start.elapsed().as_secs_f64());
        sky::draw(dc, &area, elapsed);
        if DRAFT_OPEN.get()
            && let Some(bounds) = draft_bounds(&area)
        {
            icons::rounded_fill(dc, &bounds, icons::BUTTON, BACKGROUND);
        }
        if buffer != 0 {
            EndBufferedPaint(buffer, 1);
        }
    }
}

unsafe extern "system" fn window_proc(hwnd: isize, msg: u32, wp: usize, lp: isize) -> isize {
    // Windows supplies the callback arguments.
    unsafe {
        match msg {
            WM_DESTROY => PostQuitMessage(0),
            WM_SIZE => position_draft(hwnd),
            WM_COMMAND if wp >> 16 == EN_CHANGE && PANEL.get().searching => {
                InvalidateRect(
                    hwnd,
                    &Rect {
                        left: 0,
                        top: 132,
                        right: SIDEBAR_WIDTH - 1,
                        bottom: 160,
                    },
                    0,
                );
            }
            WM_CTLCOLOREDIT => {
                let dc = wp as isize;
                SetTextColor(dc, icons::TEXT);
                SetBkColor(dc, icons::BUTTON);
                SetDCBrushColor(dc, icons::BUTTON);
                return GetStockObject(DC_BRUSH);
            }
            WM_ERASEBKGND => return 1,
            WM_TIMER if wp == 1 => {
                let mut area = Rect::default();
                let width = PANEL.get().width();
                if IsIconic(hwnd) == 0 && GetClientRect(hwnd, &mut area) != 0 && area.right > width
                {
                    area.left = width;
                    InvalidateRect(hwnd, &area, 0);
                }
            }
            WM_PAINT => {
                let mut paint = Paint::default();
                let dc = BeginPaint(hwnd, &mut paint);
                if dc != 0 {
                    paint_window(hwnd, dc, &paint.area);
                }
                EndPaint(hwnd, &paint);
            }
            WM_SETCURSOR if lp as u16 == HTCLIENT as u16 => {
                SetCursor(LoadCursorW(0, IDC_HAND));
                return 1;
            }
            WM_MOUSEMOVE | WM_NCMOUSEMOVE => {
                let mut panel = PANEL.get();
                let over = if msg == WM_MOUSEMOVE {
                    panel.row_at(lp as i16 as i32, (lp >> 16) as i16 as i32)
                } else {
                    None
                };
                if over != panel.hovering {
                    let old = panel.hovering;
                    panel.hovering = over;
                    PANEL.set(panel);
                    for row in [old, over].into_iter().flatten() {
                        InvalidateRect(hwnd, &panel.row(row), 0);
                    }
                }
                return DefWindowProcW(hwnd, msg, wp, lp);
            }
            WM_LBUTTONDOWN => {
                let mut panel = PANEL.get();
                let x = lp as i16 as i32;
                let y = (lp >> 16) as i16 as i32;
                if panel.over_toggle(x, y) {
                    close_search(hwnd);
                    panel.searching = false;
                    panel.hovering = None;
                    panel.collapsed = !panel.collapsed;
                    PANEL.set(panel);
                    position_draft(hwnd);
                    InvalidateRect(hwnd, null(), 0);
                } else if panel.row_at(x, y) == Some(Row::Chat) {
                    close_search(hwnd);
                    open_draft(hwnd);
                } else if panel.over_search_icon(x, y) || panel.row_at(x, y) == Some(Row::Search) {
                    open_search(hwnd);
                }
            }
            WM_NCHITTEST => {
                let mut rect = Rect::default();
                if GetWindowRect(hwnd, &mut rect) == 0 {
                    return HTCAPTION;
                }
                let x = lp as i16 as i32 - rect.left;
                let y = (lp >> 16) as i16 as i32 - rect.top;
                let panel = PANEL.get();
                if panel.over_toggle(x, y)
                    || panel.over_search_icon(x, y)
                    || panel.row_at(x, y).is_some()
                {
                    return HTCLIENT;
                }
                if IsZoomed(hwnd) != 0 {
                    return HTCAPTION;
                }
                return hit_test(&rect, lp, 6 * GetDpiForWindow(hwnd) as i32 / 96);
            }
            _ => return DefWindowProcW(hwnd, msg, wp, lp),
        }
        0
    }
}
