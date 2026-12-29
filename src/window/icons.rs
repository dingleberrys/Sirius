use super::{SIDEBAR, rgb, win32::*};

const SIZE: usize = 20;
const PIXELS: usize = SIZE * SIZE;
const INK: u32 = rgb(0xc3, 0xbd, 0xd1);
pub const BUTTON: u32 = rgb(0x24, 0x21, 0x2b);
const HOVER: u32 = rgb(0x30, 0x2b, 0x3a);
pub const TEXT: u32 = rgb(0xee, 0xeb, 0xf6);

// Mask indices match the order of the full set in tools/export-icons.ps1.
const MASKS: &[u8; 8 * PIXELS] = include_bytes!("../../assets/icons/sidebar.alpha");

#[derive(Clone, Copy)]
enum Icon {
    NewChat = 4,
    Search,
    Filter,
    Sidebar,
}

impl Icon {
    fn mask(self) -> &'static [u8] {
        &MASKS.as_chunks::<PIXELS>().0[self as usize]
    }

    unsafe fn draw(self, dc: isize, left: i32, top: i32, background: u32) {
        for (index, &opacity) in self.mask().iter().enumerate() {
            if opacity == 0 {
                continue;
            }
            let color = blend(background, INK, opacity);
            let x = left + (index % SIZE) as i32;
            let y = top + (index / SIZE) as i32;
            // The caller supplies the sidebar's active paint context.
            unsafe {
                SetPixelV(dc, x, y, color);
            }
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Sidebar {
    pub collapsed: bool,
    pub hovering: Option<Row>,
    pub searching: bool,
}

impl Sidebar {
    pub fn width(self) -> i32 {
        if self.collapsed {
            60
        } else {
            super::SIDEBAR_WIDTH
        }
    }

    fn left_center(self) -> i32 {
        if self.collapsed { 30 } else { 26 }
    }

    pub fn over_toggle(self, x: i32, y: i32) -> bool {
        (x - self.left_center()).abs() < 16 && (y - 23).abs() < 16
    }

    pub fn row(self, row: Row) -> Rect {
        let pad = if self.collapsed { 13 } else { 9 };
        let top = match row {
            Row::Chat => 56,
            Row::Search => 94,
        };
        Rect {
            left: pad,
            top,
            right: self.width() - pad,
            bottom: top + 34,
        }
    }

    pub fn row_at(self, x: i32, y: i32) -> Option<Row> {
        [Row::Chat, Row::Search].into_iter().find(|&row| {
            let rect = self.row(row);
            (rect.left..rect.right).contains(&x) && (rect.top..rect.bottom).contains(&y)
        })
    }

    pub fn over_search_icon(self, x: i32, y: i32) -> bool {
        !self.collapsed && (x - (self.width() - 56)).abs() < 15 && (y - 23).abs() < 16
    }

    pub unsafe fn draw_header(self, dc: isize) {
        unsafe {
            let left = self.left_center() - 10;
            Icon::Sidebar.draw(dc, left, 13, SIDEBAR);
            if !self.collapsed {
                Icon::Search.draw(dc, self.width() - 66, 13, SIDEBAR);
                Icon::Filter.draw(dc, self.width() - 36, 13, SIDEBAR);
            }
            for (row, icon, label) in [
                (Row::Chat, Icon::NewChat, "New chat"),
                (Row::Search, Icon::Search, "Search"),
            ] {
                let rect = self.row(row);
                let editing = row == Row::Search && self.searching;
                let fill = if editing {
                    BUTTON
                } else if self.hovering == Some(row) {
                    HOVER
                } else if row == Row::Chat {
                    BUTTON
                } else {
                    SIDEBAR
                };
                if fill != SIDEBAR {
                    rounded_fill(dc, &rect, fill, SIDEBAR);
                }
                icon.draw(dc, left, rect.top + 7, fill);
                if !self.collapsed && !editing {
                    let color = if row == Row::Chat { TEXT } else { INK };
                    draw_label(
                        dc,
                        Rect {
                            left: left + 29,
                            ..rect
                        },
                        label,
                        color,
                    );
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Row {
    Chat,
    Search,
}

pub(super) unsafe fn draw_label(dc: isize, mut bounds: Rect, label: &str, color: u32) {
    unsafe {
        let previous = SelectObject(dc, super::UI_FONT.get());
        SetBkMode(dc, TRANSPARENT);
        SetTextColor(dc, color);
        let text: Vec<_> = label.encode_utf16().collect();
        DrawTextW(
            dc,
            text.as_ptr(),
            text.len() as i32,
            &mut bounds,
            DT_VCENTER | DT_SINGLELINE,
        );
        SelectObject(dc, previous);
    }
}

fn blend(background: u32, foreground: u32, opacity: u8) -> u32 {
    let alpha = u32::from(opacity);
    let channel = |shift: u32| {
        let bg = (background >> shift) & 255;
        let fg = (foreground >> shift) & 255;
        ((bg * (255 - alpha) + fg * alpha + 127) / 255) as u8
    };
    rgb(channel(0), channel(8), channel(16))
}

// Calculate pixel coverage once at compile time. Mirror the same 9px arc
// into all four corners so their curves stay symmetric on a pixel grid.
const RADIUS: usize = 9;
const CORNER: [[u8; RADIUS]; RADIUS] = {
    let mut mask = [[0; RADIUS]; RADIUS];
    let mut y = 0;
    while y < RADIUS {
        let mut x = 0;
        while x < RADIUS {
            let mut inside = 0;
            let mut sample = 0;
            while sample < 64 {
                let dx = (RADIUS - x) * 16 - (sample % 8) * 2 - 1;
                let dy = (RADIUS - y) * 16 - (sample / 8) * 2 - 1;
                if dx * dx + dy * dy <= RADIUS * RADIUS * 256 {
                    inside += 1;
                }
                sample += 1;
            }
            mask[y][x] = ((inside * 255 + 32) / 64) as u8;
            x += 1;
        }
        y += 1;
    }
    mask
};

pub(super) unsafe fn rounded_fill(dc: isize, rect: &Rect, color: u32, background: u32) {
    unsafe {
        let previous = SetDCBrushColor(dc, color);
        FillRect(dc, rect, GetStockObject(DC_BRUSH));
        SetDCBrushColor(dc, previous);
        for (dy, row) in CORNER.iter().enumerate() {
            for (dx, &alpha) in row.iter().enumerate() {
                if alpha == 255 {
                    break;
                }
                let pixel = blend(background, color, alpha);
                for x in [rect.left + dx as i32, rect.right - 1 - dx as i32] {
                    for y in [rect.top + dy as i32, rect.bottom - 1 - dy as i32] {
                        SetPixelV(dc, x, y, pixel);
                    }
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corners_blend_symmetrically_into_the_surface() {
        assert_eq!(CORNER[0][0], 0);
        assert_eq!(CORNER[RADIUS - 1][RADIUS - 1], 255);
        assert!(CORNER.iter().flatten().any(|a| (1..255).contains(a)));
        for (y, row) in CORNER.iter().enumerate() {
            assert!(row.is_sorted());
            for (x, alpha) in row.iter().enumerate() {
                assert_eq!(*alpha, CORNER[x][y]);
            }
        }
    }

    #[test]
    fn icons_have_antialiasing_and_clear_margins() {
        for mask in MASKS.as_chunks::<PIXELS>().0 {
            assert!(mask.iter().any(|&a| a > 200));
            assert!(mask.iter().any(|&a| (20..200).contains(&a)));
            assert!(mask[..SIZE].iter().all(|&a| a == 0));
            assert!(mask[PIXELS - SIZE..].iter().all(|&a| a == 0));
            for row in mask.as_chunks::<SIZE>().0 {
                assert_eq!((row[0], row[SIZE - 1]), (0, 0));
            }
        }
    }

    #[test]
    fn toggle_stays_on_the_left() {
        let open = Sidebar::default();
        assert!(!open.over_toggle(234, 30));
        assert!(open.over_toggle(30, 30));
        assert!(!open.over_toggle(270, 30));
        let closed = Sidebar {
            collapsed: true,
            ..open
        };
        assert!(closed.over_toggle(30, 30));
        assert!(!closed.over_toggle(234, 30));
    }

    #[test]
    fn new_chat_has_a_separate_hit_area_in_both_layouts() {
        for collapsed in [false, true] {
            let panel = Sidebar {
                collapsed,
                ..Sidebar::default()
            };
            assert_eq!(panel.row_at(26, 73), Some(Row::Chat));
            assert_eq!(panel.row_at(26, 23), None);
            assert!(!panel.over_toggle(26, 61));
            assert_eq!(panel.row_at(240, 73).is_some(), !collapsed);
            assert_eq!(panel.row_at(299, 73), None);
            assert_eq!(panel.row_at(26, 91), None);
            assert_eq!(panel.row_at(26, 111), Some(Row::Search));
            assert_eq!(panel.over_search_icon(244, 23), !collapsed);
        }
    }
}
