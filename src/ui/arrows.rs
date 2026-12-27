//! The Arrows board. Each arrow is a heavy line through the middle of its
//! cells, from a stub at the tail to a head, in a colour unlike its
//! neighbours'. The arrow under the cursor is lit and the way out ahead of
//! its head is shaded. A freed arrow slides off along its own line; a
//! blocked one flashes red with the arrow in its way.

use super::theme::{ACCENT, CORAL, FAINT, MUTED, TEXT, WHITE, bold, caption, center, fg, fill, mix, put};
use crate::games::arrows::{Arrow, Arrows, COLORS, Dir, LIVES};
use ratatui::{
    Frame,
    buffer::Buffer,
    layout::{Rect, Size},
    style::{Color, Style},
    text::{Line, Span},
};

pub const KEYS: &[(&str, &str)] = &[
    ("←↑↓→", "move"),
    ("enter", "fire"),
    ("r", "new board"),
    ("esc", "library"),
    ("q", "quit"),
];

const BOARD: Color = Color::Rgb(26, 27, 38);
const EDGE: Color = Color::Rgb(200, 110, 160);
/// Colours for arrows; neighbours never share one.
const PALETTE: [Color; COLORS] = [
    Color::Rgb(110, 190, 255),
    Color::Rgb(255, 145, 120),
    Color::Rgb(250, 205, 90),
    Color::Rgb(190, 145, 255),
    Color::Rgb(120, 220, 150),
    Color::Rgb(245, 150, 210),
];
/// Cell width and height, largest first. Each is about square on screen.
const SIZES: [(u16, u16); 3] = [(6, 3), (4, 2), (2, 1)];
/// Time for a leaving arrow to move one cell.
pub const SLIDE_MS: u64 = 28;
/// How long a blocked pick flashes, and each flash.
const FLASH_MS: u64 = 720;
const BLINK_MS: u64 = 120;

/// Lives as hearts, and arrows left of the board's total.
pub fn status(g: &Arrows) -> Line<'static> {
    let lost = usize::from(LIVES - g.lives);
    Line::from(vec![
        Span::raw(" "),
        Span::styled("LIVES ", fg(MUTED)),
        Span::styled("♥".repeat(usize::from(g.lives)), bold(CORAL)),
        Span::styled("♥".repeat(lost), fg(FAINT)),
        Span::styled(" · ", fg(FAINT)),
        Span::styled("ARROWS ", fg(MUTED)),
        Span::styled(format!("{}/{}", g.left(), g.arrows.len()), bold(TEXT)),
        Span::raw(" "),
    ])
}

/// The board (rows, columns) that fills a terminal of this size with 2×1
/// cells, and never smaller than 6×6. Besides the frames, the board keeps a
/// column to balance its lines.
pub fn full_screen(term: Size) -> (usize, usize) {
    let rows = usize::from(term.height.saturating_sub(4)).max(6);
    let cols = usize::from(term.width.saturating_sub(5) / 2).max(6);
    (rows, cols)
}

/// Where grid cells sit on screen: the top-left cell's corner, the cell
/// size, and the area drawing is clipped to.
#[derive(Clone, Copy)]
pub struct Grid {
    pub x: i32,
    pub y: i32,
    pub cw: i32,
    pub ch: i32,
    pub clip: Rect,
}

impl Grid {
    fn cell(&self, (r, c): (isize, isize)) -> (i32, i32) {
        (self.x + c as i32 * self.cw, self.y + r as i32 * self.ch)
    }

    fn put(&self, buf: &mut Buffer, x: i32, y: i32, s: &str, style: Style) {
        if let (Ok(x), Ok(y)) = (u16::try_from(x), u16::try_from(y)) {
            put(buf, self.clip, x, y, s, style);
        }
    }

    fn rect(&self, cell: (isize, isize)) -> Rect {
        let (x, y) = self.cell(cell);
        let r = Rect::new(x.max(0) as u16, y.max(0) as u16, self.cw as u16, self.ch as u16);
        r.intersection(self.clip)
    }
}

/// Draw an arrow through `cells`, tail first. Cells are signed so a leaving
/// arrow can run on past the edge, where it is clipped.
pub fn draw_arrow(buf: &mut Buffer, grid: Grid, cells: &[(isize, isize)], style: Style) {
    let n = cells.len();
    for (i, &cell) in cells.iter().enumerate() {
        let back = (i > 0).then(|| Dir::between(cell, cells[i - 1]));
        let on = (i + 1 < n).then(|| Dir::between(cell, cells[i + 1]));
        let (x0, y0) = grid.cell(cell);
        let (cx, cy) = (x0 + grid.cw / 2, y0 + (grid.ch - 1) / 2);
        for d in [back, on].into_iter().flatten() {
            match d {
                Dir::Left => (x0..cx).for_each(|x| grid.put(buf, x, cy, "━", style)),
                Dir::Right => (cx + 1..x0 + grid.cw).for_each(|x| grid.put(buf, x, cy, "━", style)),
                Dir::Up => (y0..cy).for_each(|y| grid.put(buf, cx, y, "┃", style)),
                Dir::Down => (cy + 1..y0 + grid.ch).for_each(|y| grid.put(buf, cx, y, "┃", style)),
            }
        }
        let middle = match (back, on) {
            (Some(b), None) => head(b.back()),
            (None, Some(d)) => tail(d),
            (Some(a), Some(b)) => joint(a, b),
            (None, None) => "•",
        };
        grid.put(buf, cx, cy, middle, style);
    }
}

fn head(d: Dir) -> &'static str {
    match d {
        Dir::Up => "▲",
        Dir::Down => "▼",
        Dir::Left => "◀",
        Dir::Right => "▶",
    }
}

/// A half line from the middle of the tail cell toward the next cell.
fn tail(d: Dir) -> &'static str {
    match d {
        Dir::Up => "╹",
        Dir::Down => "╻",
        Dir::Left => "╸",
        Dir::Right => "╺",
    }
}

fn joint(a: Dir, b: Dir) -> &'static str {
    use Dir::*;
    match (a, b) {
        (Left, Right) | (Right, Left) => "━",
        (Up, Down) | (Down, Up) => "┃",
        (Down, Right) | (Right, Down) => "┏",
        (Down, Left) | (Left, Down) => "┓",
        (Up, Right) | (Right, Up) => "┗",
        _ => "┛",
    }
}

/// The arrow's colour; touching arrows never share one.
pub fn color(a: &Arrow) -> Color {
    PALETTE[a.color % PALETTE.len()]
}

/// A leaving arrow's cells `since` ms after it was freed: it follows its own
/// line and then runs straight on. `None` once it is off the board.
pub fn leaving(g: &Arrows, i: usize, since: u64) -> Option<Vec<(isize, isize)>> {
    let a = &g.arrows[i];
    let (n, ray) = (a.cells.len(), g.ray(i).len());
    let moved = (since / SLIDE_MS) as usize;
    if moved >= n + ray {
        return None;
    }
    let (dr, dc) = a.dir().step();
    let (hr, hc) = a.head();
    let path = a.cells.iter().map(|&(r, c)| (r as isize, c as isize));
    let ahead = (1..=(n + ray) as isize).map(|k| (hr as isize + dr * k, hc as isize + dc * k));
    Some(path.chain(ahead).skip(moved).take(n).collect())
}

pub fn render(frame: &mut Frame, area: Rect, g: &Arrows, since: u64) {
    let (cols, rows) = (g.cols as u16, g.rows as u16);
    // A cell's middle is just past its centre when its size is even, so one
    // more column (and row) on the far side keeps the lines centred.
    let pad = |size: u16| (size + 1) % 2;
    let found = SIZES.iter().find_map(|&(cw, ch)| {
        center(area, cols * cw + 2 + pad(cw), rows * ch + 2 + pad(ch)).map(|r| (r, cw, ch))
    });
    let Some((board, cw, ch)) = found else {
        return super::too_small(frame, area, (cols * 2 + 3, rows + 2));
    };
    let caption = if g.lost() {
        Some(caption("OUT OF LIVES", "r new board", CORAL))
    } else if g.won {
        Some(caption("BOARD CLEARED", "r new board", ACCENT))
    } else {
        None
    };
    let block = super::board_block(EDGE, caption);
    let inner = block.inner(board);
    frame.render_widget(block, board);
    let buf = frame.buffer_mut();
    fill(buf, inner, BOARD);
    let grid = Grid { x: inner.x.into(), y: inner.y.into(), cw: cw.into(), ch: ch.into(), clip: inner };
    let at = |(r, c): (usize, usize)| (r as isize, c as isize);

    // A blocked pick flashes, with the way to the arrow in its way shaded red.
    let blocked = g.shot.and_then(|s| Some((s.arrow, s.blocker?))).filter(|_| since < FLASH_MS);
    let flash = blocked.is_some() && (since / BLINK_MS).is_multiple_of(2);
    let picked = g.board[g.cursor.0][g.cursor.1];
    let (lit, shade) = match blocked {
        Some((i, _)) => (Some(i), CORAL),
        None => (picked, ACCENT),
    };
    if let Some(i) = lit {
        for cell in g.ray(i).into_iter().take_while(|&(r, c)| g.board[r][c].is_none()) {
            fill(buf, grid.rect(at(cell)), mix(BOARD, shade, 0.16));
        }
    }
    fill(buf, grid.rect(at(g.cursor)), mix(BOARD, ACCENT, 0.3));

    for (r, row) in g.board.iter().enumerate() {
        for (c, arrow) in row.iter().enumerate() {
            if arrow.is_none() {
                let (x, y) = grid.cell(at((r, c)));
                grid.put(buf, x + grid.cw / 2, y + (grid.ch - 1) / 2, "·", fg(FAINT));
            }
        }
    }
    for (i, a) in g.arrows.iter().enumerate().filter(|(_, a)| !a.out) {
        let style = if flash && blocked.is_some_and(|(s, b)| i == s || i == b) {
            bold(CORAL)
        } else if Some(i) == picked {
            bold(WHITE)
        } else {
            fg(color(a))
        };
        let cells: Vec<_> = a.cells.iter().map(|&cell| at(cell)).collect();
        draw_arrow(buf, grid, &cells, style);
    }
    if let Some(shot) = g.shot.filter(|s| s.blocker.is_none())
        && let Some(cells) = leaving(g, shot.arrow, since)
    {
        draw_arrow(buf, grid, &cells, bold(WHITE));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(buf: &Buffer) -> Vec<String> {
        (0..buf.area.height)
            .map(|y| (0..buf.area.width).map(|x| buf[(x, y)].symbol().to_string()).collect())
            .collect()
    }

    #[test]
    fn arrows_are_lines_with_a_tail_and_a_head() {
        let area = Rect::new(0, 0, 8, 3);
        let mut buf = Buffer::empty(area);
        let grid = Grid { x: 0, y: 0, cw: 2, ch: 1, clip: area };
        draw_arrow(&mut buf, grid, &[(0, 0), (0, 1), (0, 2), (1, 2), (2, 2), (2, 3)], Style::new());
        assert_eq!(text(&buf), [" ╺━━━┓  ", "     ┃  ", "     ┗━▶"]);
        // Big cells keep the line unbroken.
        let area = Rect::new(0, 0, 8, 4);
        let mut buf = Buffer::empty(area);
        let grid = Grid { x: 0, y: 0, cw: 4, ch: 2, clip: area };
        draw_arrow(&mut buf, grid, &[(1, 0), (0, 0), (0, 1)], Style::new());
        assert_eq!(text(&buf), ["  ┏━━━▶ ", "  ┃     ", "  ╹     ", "        "]);
    }

    #[test]
    fn a_freed_arrow_slides_along_its_line_and_off() {
        let mut g = Arrows::seeded(3, 4, 1);
        g.arrows = vec![Arrow { cells: vec![(2, 0), (1, 0), (1, 1)], out: true, color: 0 }];
        assert_eq!(leaving(&g, 0, 0), Some(vec![(2, 0), (1, 0), (1, 1)]));
        assert_eq!(leaving(&g, 0, SLIDE_MS), Some(vec![(1, 0), (1, 1), (1, 2)]));
        assert_eq!(leaving(&g, 0, 4 * SLIDE_MS), Some(vec![(1, 3), (1, 4), (1, 5)]));
        assert_eq!(leaving(&g, 0, 5 * SLIDE_MS), None, "gone once its tail is past the edge");
    }

    #[test]
    fn full_screen_fills_the_terminal() {
        assert_eq!(full_screen(Size::new(80, 24)), (20, 37));
        assert_eq!(full_screen(Size::new(14, 8)), (6, 6), "never smaller than 6×6");
    }
}
