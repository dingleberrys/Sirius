use super::{rgb, win32::*};

struct Font(isize);

impl Drop for Font {
    fn drop(&mut self) {
        // The font is deselected after every frame.
        unsafe {
            DeleteObject(self.0);
        }
    }
}

thread_local! {
    static FONT: Font = {
        let face: Vec<_> = "Consolas\0".encode_utf16().collect();
        Font(unsafe { CreateFontW(-16, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 4, 0, face.as_ptr()) })
    };
}

struct Canvas {
    dc: isize,
    left: i32,
    width: f64,
    height: f64,
}

impl Canvas {
    // All coordinates refer to the visual center of an ASCII character.
    fn mark(&self, x: f64, y: f64, glyph: u8, light: f64) {
        if light < 0.02 || x < -6.0 || x > self.width + 6.0 || y < -10.0 || y > self.height + 10.0 {
            return;
        }
        let baseline = match glyph {
            b'.' => 12,
            b'*' => 6,
            _ => 9,
        };
        // Dim lavender tails become almost white at the center of a star.
        let t = light.min(1.0);
        let color = rgb(
            (17.0 + 229.0 * t) as u8,
            (16.0 + 189.0 * t + 34.0 * t * t) as u8,
            (20.0 + 286.0 * t) as u8,
        );
        let x = self.left + x.round() as i32 - 4;
        let y = y.round() as i32 - baseline;
        // The paint DC and selected font live for the entire frame.
        unsafe {
            SetTextColor(self.dc, color);
            TextOutW(self.dc, x, y, &u16::from(glyph), 1);
        }
    }

    fn background(&self, time: f64) {
        // A fixed seed keeps the faint points still while their brightness changes.
        let mut seed = 1937_u32;
        let mut random = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            f64::from(seed) / f64::from(u32::MAX)
        };
        let count = (self.width * self.height / 12500.0).min(300.0) as usize;
        for i in 0..count {
            let x = random() * self.width;
            let y = random() * self.height;
            let pulse = (time * (0.5 + random() * 0.4) + random() * std::f64::consts::TAU).sin();
            let brightness = (0.12 + random() * 0.22) * (0.8 + 0.2 * pulse);
            let glyph = if i % 13 == 3 { b'+' } else { b'.' };
            self.mark(x, y, glyph, brightness);
        }
    }

    fn meteor(&self, time: f64) {
        // Leave negative space around a single moving star. Vary the path on each pass.
        const SECONDS_PER_PASS: f64 = 22.0;
        const PATHS: [(f64, f64); 4] = [(0.23, 0.44), (0.06, 0.49), (0.38, 0.39), (0.13, 0.61)];
        let cycle = time / SECONDS_PER_PASS + 0.39;
        let (start, fall) = PATHS[cycle as usize % PATHS.len()];
        let phase = cycle.fract();
        let x = self.width * (1.0 - phase);
        let y = self.height * (start + phase * fall);
        let slope = self.height * fall / self.width;
        let fade = (phase.min(1.0 - phase) * 7.0).min(1.0);

        self.mark(x, y, b'*', fade * 0.93);
        for i in 0..12 {
            let t = f64::from(i) / 12.0;
            let dx = 10.0 + 74.0 * t + 38.0 * t * t;
            self.mark(
                x + dx,
                y - slope * dx,
                b'.',
                fade * 0.61 * (1.0 - t).powi(2),
            );
        }
    }
}
pub(super) unsafe fn draw(dc: isize, area: &Rect, time: f64) {
    let sky = Canvas {
        dc,
        left: area.left,
        width: f64::from(area.right - area.left),
        height: f64::from(area.bottom),
    };
    FONT.with(|font| unsafe {
        let old_font = SelectObject(dc, font.0);
        SetBkMode(dc, TRANSPARENT);
        sky.background(time);
        sky.meteor(time);
        SelectObject(dc, old_font);
    });
}
