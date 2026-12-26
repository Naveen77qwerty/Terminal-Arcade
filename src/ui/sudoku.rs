//! The Sudoku screen: the grid with faint lines between cells and bright
//! ones round the boxes, as large as fits. The cursor's row, column and box
//! are shaded, as are other cells with its digit, and clashing digits turn
//! red. On a small terminal the lines go and the boxes are shaded instead.

use super::theme::{ACCENT, CORAL, FAINT, TEXT, caption, center, fill, put, stats};
use crate::games::{Level, sudoku::Sudoku};
use ratatui::{
    Frame,
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::Line,
};

pub const KEYS: &[(&str, &str)] = &[
    ("←↑↓→", "move"),
    ("1-9", "fill"),
    ("⌫/0", "clear"),
    ("r", "new puzzle"),
    ("esc", "library"),
    ("q", "quit"),
];

const BOX: Color = Color::Rgb(130, 140, 255);
const CELL: Color = Color::Rgb(20, 21, 30);
/// The other shade of box, when there are no lines.
const CELL_ALT: Color = Color::Rgb(30, 32, 46);
const PEER: Color = Color::Rgb(34, 36, 54);
const SAME: Color = Color::Rgb(44, 52, 90);
const CURSOR: Color = Color::Rgb(70, 80, 140);

pub fn status(g: &Sudoku) -> Line<'static> {
    stats(&[("LEVEL", name(g.level).to_string()), ("LEFT", g.left().to_string())])
}

pub fn name(level: Level) -> &'static str {
    match level {
        Level::Easy => "Easy",
        Level::Normal => "Medium",
        Level::Hard => "Hard",
    }
}

/// The colours of the cell at (`r`, `c`): background, and digit.
fn colors(g: &Sudoku, r: usize, c: usize, plain: Color) -> (Color, Style) {
    let (cr, cc) = g.cursor;
    let d = g.board[r][c];
    let bg = if g.won {
        plain
    } else if (r, c) == g.cursor {
        CURSOR
    } else if d != 0 && d == g.board[cr][cc] {
        SAME
    } else if r == cr || c == cc || (r / 3, c / 3) == (cr / 3, cc / 3) {
        PEER
    } else {
        plain
    };
    let style = if g.conflict(r, c) {
        Style::new().fg(CORAL).add_modifier(Modifier::BOLD)
    } else if g.given[r][c] {
        Style::new().fg(TEXT).add_modifier(Modifier::BOLD)
    } else {
        Style::new().fg(ACCENT)
    };
    (bg, style.bg(bg))
}

fn digit(d: u8) -> String {
    if d == 0 { " ".into() } else { d.to_string() }
}

/// Cells `cw`×`ch` with a line round each, or the compact grid with none.
pub fn render(frame: &mut Frame, area: Rect, g: &Sudoku) {
    let buf = frame.buffer_mut();
    let lined = [(7, 3), (5, 2), (3, 1)].into_iter().find_map(|(cw, ch)| center(area, 9 * cw + 10, 9 * ch + 10).map(|r| (r, cw, ch)));
    let board = if let Some((r, cw, ch)) = lined {
        draw_lined(buf, r, g, cw, ch);
        r
    } else if let Some(r) = center(area, 29, 11) {
        draw_compact(buf, r, g);
        r
    } else {
        return super::too_small(frame, area, (29, 11));
    };
    if g.won {
        let line = caption("SOLVED", "r new puzzle", ACCENT);
        let w = line.width() as u16;
        if w <= board.width {
            buf.set_line(board.x + (board.width - w) / 2, board.bottom() - 1, &line, w);
        }
    }
}

fn draw_lined(buf: &mut Buffer, area: Rect, g: &Sudoku, cw: u16, ch: u16) {
    let at = |i: u16, size: u16| i * (size + 1);
    for i in 0..=9u16 {
        for j in 0..=9u16 {
            let (x, y) = (area.x + at(i, cw), area.y + at(j, ch));
            let joint = match (i, j) {
                (0, 0) => "╭",
                (9, 0) => "╮",
                (0, 9) => "╰",
                (9, 9) => "╯",
                (_, 0) => "┬",
                (_, 9) => "┴",
                (0, _) => "├",
                (9, _) => "┤",
                _ => "┼",
            };
            let bright = |k: u16| if k.is_multiple_of(3) { BOX } else { FAINT };
            put(buf, area, x, y, joint, Style::new().fg(if i % 3 == 0 || j % 3 == 0 { BOX } else { FAINT }));
            if i < 9 {
                put(buf, area, x + 1, y, &"─".repeat(cw.into()), Style::new().fg(bright(j)));
            }
            if j < 9 {
                for dy in 1..=ch {
                    put(buf, area, x, y + dy, "│", Style::new().fg(bright(i)));
                }
            }
        }
    }
    for r in 0..9 {
        for c in 0..9 {
            let (x, y) = (area.x + at(c as u16, cw) + 1, area.y + at(r as u16, ch) + 1);
            let (bg, style) = colors(g, r, c, CELL);
            fill(buf, Rect::new(x, y, cw, ch), bg);
            put(buf, area, x + cw / 2, y + ch / 2, &digit(g.board[r][c]), style);
        }
    }
}

fn draw_compact(buf: &mut Buffer, area: Rect, g: &Sudoku) {
    let block = super::board_block(BOX, None);
    let inner = block.inner(area);
    ratatui::widgets::Widget::render(block, area, buf);
    for r in 0..9 {
        for c in 0..9 {
            let plain = if (r / 3 + c / 3) % 2 == 0 { CELL } else { CELL_ALT };
            let (bg, style) = colors(g, r, c, plain);
            let (x, y) = (inner.x + c as u16 * 3, inner.y + r as u16);
            fill(buf, Rect::new(x, y, 3, 1), bg);
            put(buf, inner, x + 1, y, &digit(g.board[r][c]), style);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    fn screen(g: &Sudoku, w: u16, h: u16) -> Buffer {
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| render(f, f.area(), g)).unwrap();
        t.backend().buffer().clone()
    }

    fn text(buf: &Buffer) -> String {
        buf.content().iter().map(|c| c.symbol()).collect()
    }

    #[test]
    fn the_grid_grows_with_the_terminal_and_shows_every_clue() {
        let g = Sudoku::seeded(Level::Easy, 1);
        let clues = 81 - g.left();
        for (w, h) in [(29, 11), (38, 12), (37, 19), (78, 22), (120, 40)] {
            let buf = screen(&g, w, h);
            let shown = buf.content().iter().filter(|c| c.symbol().chars().all(|ch| ch.is_ascii_digit()) && c.symbol() != " ").count();
            assert_eq!(shown, clues, "{w}x{h}");
        }
        assert!(text(&screen(&g, 37, 19)).contains('┼'), "lines when they fit");
        assert!(!text(&screen(&g, 36, 18)).contains('┼'), "none when they do not");
        assert!(text(&screen(&g, 28, 11)).contains("too small"));
    }

    #[test]
    fn the_cursor_and_clashes_stand_out() {
        let mut g = Sudoku::seeded(Level::Easy, 2);
        let buf = screen(&g, 78, 22);
        assert!(buf.content().iter().any(|c| c.bg == CURSOR));
        let (r, c) = (0..81).map(|i| (i / 9, i % 9)).find(|&(r, c)| !g.given[r][c]).unwrap();
        let clash = (0..9).find(|&cc| g.given[r][cc]).unwrap();
        g.board[r][c] = g.board[r][clash];
        assert!(screen(&g, 78, 22).content().iter().any(|c| c.fg == CORAL));
    }

    #[test]
    fn a_solved_grid_says_so() {
        let mut g = Sudoku::seeded(Level::Easy, 3);
        g.board = g.solution;
        g.won = true;
        for (w, h) in [(29, 11), (78, 22)] {
            assert!(text(&screen(&g, w, h)).contains("SOLVED"), "{w}x{h}");
        }
    }
}
