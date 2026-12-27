//! Half-block pixels. A terminal cell is about twice as tall as it is wide, so
//! splitting it into a top and bottom pixel (`▀` with separate fg/bg colours)
//! gives nearly square pixels and twice the vertical resolution.
use super::theme::center;
use ratatui::{buffer::Buffer, layout::Rect, style::Color};

pub struct Canvas {
    pub w: i32,
    pub h: i32,
    px: Vec<Option<Color>>,
}

impl Canvas {
    /// A canvas covering `area`: one pixel per column, two per row.
    pub fn new(area: Rect) -> Self {
        let (w, h) = (area.width as i32, area.height as i32 * 2);
        Self { w, h, px: vec![None; (w * h) as usize] }
    }

    pub fn set(&mut self, x: i32, y: i32, c: Color) {
        if (0..self.w).contains(&x) && (0..self.h).contains(&y) {
            self.px[(y * self.w + x) as usize] = Some(c);
        }
    }

    pub(super) fn get(&self, x: i32, y: i32) -> Option<Color> {
        if (0..self.w).contains(&x) && (0..self.h).contains(&y) {
            self.px[(y * self.w + x) as usize]
        } else {
            None
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set(xx, yy, c);
            }
        }
    }

    /// Draw `n` in a 3×5 block font, each font pixel `scale` canvas pixels wide.
    pub fn number(&mut self, x: i32, y: i32, n: u32, scale: i32, c: Color) {
        for (i, d) in n.to_string().bytes().enumerate() {
            let left = x + i as i32 * 4 * scale;
            for (row, bits) in DIGITS[(d - b'0') as usize].iter().enumerate() {
                for col in 0..3 {
                    if bits >> (2 - col) & 1 == 1 {
                        self.rect(left + col * scale, y + row as i32 * scale, scale, scale, c);
                    }
                }
            }
        }
    }

    pub fn draw(&self, buf: &mut Buffer, area: Rect) {
        for row in 0..area.height {
            for col in 0..area.width {
                let top = self.get(col as i32, row as i32 * 2);
                let bottom = self.get(col as i32, row as i32 * 2 + 1);
                let Some(cell) = buf.cell_mut((area.x + col, area.y + row)) else {
                    continue;
                };
                match (top, bottom) {
                    (None, None) => {}
                    (Some(t), None) => {
                        cell.set_char('▀').set_fg(t).set_bg(Color::Reset);
                    }
                    (None, Some(b)) => {
                        cell.set_char('▄').set_fg(b).set_bg(Color::Reset);
                    }
                    (Some(t), Some(b)) => {
                        cell.set_char('▀').set_fg(t).set_bg(b);
                    }
                }
            }
        }
    }
}

/// Width in canvas pixels of `n` drawn with [`Canvas::number`].
pub fn number_width(n: u32, scale: i32) -> i32 {
    (n.to_string().len() as i32 * 4 - 1) * scale
}

const DIGITS: [[u8; 5]; 10] = [
    [0b111, 0b101, 0b101, 0b101, 0b111],
    [0b010, 0b110, 0b010, 0b010, 0b111],
    [0b111, 0b001, 0b111, 0b100, 0b111],
    [0b111, 0b001, 0b111, 0b001, 0b111],
    [0b101, 0b101, 0b111, 0b001, 0b001],
    [0b111, 0b100, 0b111, 0b001, 0b111],
    [0b111, 0b100, 0b111, 0b101, 0b111],
    [0b111, 0b001, 0b010, 0b010, 0b010],
    [0b111, 0b101, 0b111, 0b101, 0b111],
    [0b111, 0b101, 0b111, 0b001, 0b111],
];

/// Terminal size of a `gw`×`gh` cell grid drawn `k`×`k` pixels per cell
/// (`k` columns by `k/2` rows, so cells stay square at every scale).
pub fn grid_size(gw: u16, gh: u16, k: u16) -> (u16, u16) {
    (gw * k, (gh * k).div_ceil(2))
}

/// The largest scale `k` (1..=`max`) at which the grid plus a 1-cell border
/// fits, with the bordered rectangle centred in `area`.
pub fn fit_grid(area: Rect, gw: u16, gh: u16, max: u16) -> Option<(Rect, u16)> {
    (1..=max).rev().find_map(|k| {
        let (w, h) = grid_size(gw, gh, k);
        center(area, w + 2, h + 2).map(|r| (r, k))
    })
}

/// Paint a grid whose cell colours come from `color_at(x, y)`, `k` pixels per cell.
pub fn grid(buf: &mut Buffer, area: Rect, (gw, gh): (u16, u16), k: u16, color_at: impl Fn(i32, i32) -> Color) {
    let mut canvas = Canvas::new(area);
    let k = k as i32;
    for y in 0..gh as i32 {
        for x in 0..gw as i32 {
            canvas.rect(x * k, y * k, k, k, color_at(x, y));
        }
    }
    canvas.draw(buf, area);
}
