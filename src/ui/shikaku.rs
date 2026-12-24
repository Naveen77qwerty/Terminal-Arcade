//! The Shikaku board. Cells are dark tiles with gutters between them; a
//! rectangle you draw joins its tiles into one block. A block is bright when
//! it holds one number equal to its area and dim when it does not, and
//! touching blocks differ in colour. The rectangle being drawn is lit in mint,
//! with its size at the top of the screen.

use super::theme::{ACCENT, INK, TEXT, WHITE, bold, caption, center, fill, mix, put, stats};
use crate::games::shikaku::{Region, Shikaku};
use ratatui::{Frame, buffer::Buffer, layout::Rect, style::Color, text::Line};

pub const KEYS: &[(&str, &str)] = &[
    ("←↑↓→", "move"),
    ("enter", "draw"),
    ("x", "erase"),
    ("r", "new puzzle"),
    ("esc", "library"),
    ("q", "quit"),
];
/// While a rectangle is being drawn.
pub const DRAWING_KEYS: &[(&str, &str)] = &[
    ("←↑↓→", "stretch"),
    ("enter", "place"),
    ("x", "cancel"),
    ("r", "new puzzle"),
    ("esc", "library"),
    ("q", "quit"),
];

const BOARD: Color = Color::Rgb(26, 27, 38);
const TILE_A: Color = Color::Rgb(46, 48, 64);
const TILE_B: Color = Color::Rgb(52, 54, 72);
const DRAWING: Color = Color::Rgb(46, 112, 96);
const EDGE: Color = Color::Rgb(120, 200, 230);
/// Block colours; touching blocks never share one if it can be helped.
pub const PALETTE: [Color; 6] = [
    Color::Rgb(100, 175, 235),
    Color::Rgb(240, 150, 115),
    Color::Rgb(232, 198, 96),
    Color::Rgb(178, 140, 235),
    Color::Rgb(120, 205, 145),
    Color::Rgb(235, 140, 190),
];
/// Cell width and height, gutter included, largest first.
const SIZES: [(u16, u16); 4] = [(8, 4), (6, 3), (4, 2), (3, 1)];

pub fn keys(g: &Shikaku) -> &'static [(&'static str, &'static str)] {
    if g.anchor.is_some() { DRAWING_KEYS } else { KEYS }
}

/// While drawing, the rectangle's size; otherwise how many numbers sit in a
/// rectangle that fits them.
pub fn status(g: &Shikaku) -> Line<'static> {
    if let Some(p) = g.pending() {
        let (w, h) = (p.right - p.left + 1, p.bottom - p.top + 1);
        return stats(&[("SIZE", format!("{w}×{h} = {}", p.area()))]);
    }
    let numbers = g.clues.iter().flatten().flatten().count();
    let done = g.regions.iter().filter(|&&r| g.satisfied(r)).count();
    stats(&[("DONE", format!("{done}/{numbers}"))])
}

/// Where cells sit on screen: the top-left cell's corner and the cell size,
/// gutter included. Gutters run along each block's right side, and along its
/// bottom when cells are more than one row tall.
#[derive(Clone, Copy)]
pub struct Grid {
    pub x: u16,
    pub y: u16,
    pub cw: u16,
    pub ch: u16,
}

impl Grid {
    fn gutter(&self) -> u16 {
        u16::from(self.ch > 1)
    }

    /// The block a rectangle of cells is drawn as.
    pub fn block(&self, g: Region) -> Rect {
        let (w, h) = ((g.right - g.left + 1) as u16, (g.bottom - g.top + 1) as u16);
        Rect::new(
            self.x + g.left as u16 * self.cw,
            self.y + g.top as u16 * self.ch,
            w * self.cw - 1,
            h * self.ch - self.gutter(),
        )
    }

    /// Write a number in the middle of a cell.
    pub fn number(&self, buf: &mut Buffer, clip: Rect, (r, c): (usize, usize), n: usize, color: Color) {
        let tile = self.block(Region::spanning((r, c), (r, c)));
        let s = n.to_string();
        let x = tile.x + tile.width.saturating_sub(s.len() as u16) / 2;
        put(buf, clip, x, tile.y + (tile.height - 1) / 2, &s, bold(color));
    }
}

/// Whether two rectangles share some of an edge.
fn touching(a: &Region, b: &Region) -> bool {
    let rows = a.top <= b.bottom && b.top <= a.bottom;
    let cols = a.left <= b.right && b.left <= a.right;
    (rows && (a.right + 1 == b.left || b.right + 1 == a.left)) || (cols && (a.bottom + 1 == b.top || b.bottom + 1 == a.top))
}

/// A colour for each rectangle, unlike the earlier ones it touches, so a
/// rectangle keeps its colour as later ones come and go.
pub fn colors(regions: &[Region]) -> Vec<Color> {
    let mut picked: Vec<usize> = Vec::with_capacity(regions.len());
    for (i, g) in regions.iter().enumerate() {
        let taken: Vec<usize> = (0..i).filter(|&j| touching(g, &regions[j])).map(|j| picked[j]).collect();
        let start = i * 5 % PALETTE.len();
        let k = (0..PALETTE.len()).map(|k| (start + k) % PALETTE.len()).find(|k| !taken.contains(k)).unwrap_or(start);
        picked.push(k);
    }
    picked.into_iter().map(|k| PALETTE[k]).collect()
}

/// A dark tile per cell, checkered so cells stay apart where there is no
/// gutter between rows.
pub fn tile(grid: Grid, buf: &mut Buffer, clip: Rect, (r, c): (usize, usize), shade: impl Fn(Color) -> Color) {
    let color = if (r + c) % 2 == 0 { TILE_A } else { TILE_B };
    fill(buf, grid.block(Region::spanning((r, c), (r, c))).intersection(clip), shade(color));
}

pub fn render(frame: &mut Frame, area: Rect, g: &Shikaku) {
    let (cols, rows) = (g.cols as u16, g.rows as u16);
    // One column (and row, where there are row gutters) of margin on the
    // near side matches the gutter on the far side.
    let found = SIZES.iter().find_map(|&(cw, ch)| {
        let gutter = u16::from(ch > 1);
        center(area, cols * cw + 3, rows * ch + gutter + 2).map(|r| (r, cw, ch))
    });
    let Some((board, cw, ch)) = found else {
        return super::too_small(frame, area, (cols * 3 + 3, rows + 2));
    };
    let caption = g.won.then(|| caption("SOLVED", "r new puzzle", ACCENT));
    let block = super::board_block(EDGE, caption);
    let inner = block.inner(board);
    frame.render_widget(block, board);
    let buf = frame.buffer_mut();
    fill(buf, inner, BOARD);
    let grid = Grid { x: inner.x + 1, y: inner.y + u16::from(ch > 1), cw, ch };

    for r in 0..g.rows {
        for c in 0..g.cols {
            if g.region_at((r, c)).is_none() {
                tile(grid, buf, inner, (r, c), |c| c);
            }
        }
    }
    for (&region, color) in g.regions.iter().zip(colors(&g.regions)) {
        let color = if g.satisfied(region) { color } else { mix(color, BOARD, 0.62) };
        fill(buf, grid.block(region), color);
    }
    let pending = g.pending();
    if let Some(p) = pending {
        fill(buf, grid.block(p), DRAWING);
    }
    if let Some(a) = g.anchor {
        fill(buf, grid.block(Region::spanning(a, a)), mix(DRAWING, ACCENT, 0.5));
    }
    fill(buf, grid.block(Region::spanning(g.cursor, g.cursor)), ACCENT);

    for (r, row) in g.clues.iter().enumerate() {
        for (c, &n) in row.iter().enumerate() {
            let Some(n) = n else { continue };
            let color = if g.cursor == (r, c) {
                INK
            } else if pending.is_some_and(|p| p.contains((r, c))) {
                WHITE
            } else if g.region_at((r, c)).is_some_and(|region| g.satisfied(region)) {
                INK
            } else {
                TEXT
            };
            grid.number(buf, inner, (r, c), n, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_leave_a_gutter_on_their_far_sides() {
        let big = Grid { x: 1, y: 1, cw: 4, ch: 2 };
        assert_eq!(big.block(Region::spanning((0, 0), (1, 2))), Rect::new(1, 1, 11, 3));
        let small = Grid { x: 1, y: 0, cw: 3, ch: 1 };
        assert_eq!(small.block(Region::spanning((2, 1), (2, 1))), Rect::new(4, 2, 2, 1), "no row gutter");
    }

    #[test]
    fn touching_rectangles_differ_in_colour() {
        let r = |a, b| Region::spanning(a, b);
        // Three in a row, one under all of them, and one only touching a corner.
        let regions = [r((0, 0), (0, 0)), r((0, 1), (0, 1)), r((0, 2), (0, 2)), r((1, 0), (1, 2)), r((2, 3), (2, 3))];
        assert!(touching(&regions[0], &regions[1]) && touching(&regions[3], &regions[2]));
        assert!(!touching(&regions[0], &regions[2]) && !touching(&regions[3], &regions[4]), "corners do not touch");
        let colors = colors(&regions);
        for (i, a) in regions.iter().enumerate() {
            for (j, b) in regions.iter().enumerate().skip(i + 1) {
                assert!(!touching(a, b) || colors[i] != colors[j], "{i} and {j}");
            }
        }
    }
}
