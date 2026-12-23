use super::theme::{ACCENT, CORAL, INK, WHITE, bold, caption, center, fill, put, stats};
use crate::games::minesweeper::Minesweeper;
use ratatui::{
    Frame,
    layout::{Rect, Size},
    style::Color,
    text::Line,
};

pub const KEYS: &[(&str, &str)] = &[
    ("←↑↓→", "move"),
    ("enter", "reveal"),
    ("f", "flag"),
    ("r", "restart"),
    ("esc", "library"),
    ("q", "quit"),
];

pub const COVER: Color = Color::Rgb(110, 116, 150);
pub const NUMBER_COLORS: [Color; 8] = [
    Color::Rgb(110, 165, 255),
    Color::Rgb(120, 220, 120),
    Color::Rgb(255, 110, 110),
    Color::Rgb(190, 130, 255),
    Color::Rgb(255, 170, 80),
    Color::Rgb(80, 220, 220),
    Color::Rgb(230, 230, 230),
    Color::Rgb(160, 160, 170),
];
const COVER_A: Color = Color::Rgb(58, 62, 84);
const COVER_B: Color = Color::Rgb(67, 71, 96);
const OPEN: Color = Color::Rgb(28, 30, 40);
const BOOM: Color = Color::Rgb(150, 45, 60);
const EDGE: Color = Color::Rgb(90, 120, 190);
/// Cell width and height, largest first.
const SIZES: [(u16, u16); 5] = [(8, 4), (6, 3), (4, 2), (3, 1), (2, 1)];

pub fn status(g: &Minesweeper) -> Line<'static> {
    stats(&[("MINES", g.mines.to_string()), ("FLAGS", g.flags().to_string())])
}

/// The field (rows, columns, mines) that fills a terminal of this size with
/// 3×1 squares, at about one mine in six, and never smaller than beginner.
pub fn full_screen(term: Size) -> (usize, usize, usize) {
    let rows = usize::from(term.height.saturating_sub(4)).max(9);
    let cols = usize::from(term.width.saturating_sub(4) / 3).max(9);
    (rows, cols, rows * cols * 16 / 100)
}

/// Covered squares are raised slate tiles in a checker, opened squares are dark
/// with coloured numbers, and the cursor is a mint tile.
pub fn render(frame: &mut Frame, area: Rect, g: &Minesweeper) {
    let (cols, rows) = (g.cols as u16, g.rows as u16);
    let found = SIZES.iter().find_map(|&(cw, ch)| center(area, cols * cw + 2, rows * ch + 2).map(|r| (r, cw, ch)));
    let Some((board, cw, ch)) = found else {
        return super::too_small(frame, area, (cols * 2 + 2, rows + 2));
    };
    let caption = if g.over {
        Some(caption("BOOM", "r restart", CORAL))
    } else if g.won {
        Some(caption("FIELD CLEARED", "r restart", ACCENT))
    } else {
        None
    };
    let block = super::board_block(EDGE, caption);
    let inner = block.inner(board);
    frame.render_widget(block, board);
    let buf = frame.buffer_mut();
    for (r, row) in g.board.iter().enumerate() {
        for (c, cell) in row.iter().enumerate() {
            let cover = if (r + c) % 2 == 0 { COVER_A } else { COVER_B };
            let (mut bg, glyph, mut fg) = if cell.revealed && cell.mine {
                (BOOM, "*".to_string(), WHITE)
            } else if cell.flagged {
                (cover, "⚑".to_string(), CORAL)
            } else if !cell.revealed {
                (cover, String::new(), COVER)
            } else if cell.adjacent == 0 {
                (OPEN, String::new(), OPEN)
            } else {
                (OPEN, cell.adjacent.to_string(), NUMBER_COLORS[cell.adjacent as usize - 1])
            };
            if g.cursor == (r, c) {
                (bg, fg) = (ACCENT, INK);
            }
            let rect = Rect::new(inner.x + c as u16 * cw, inner.y + r as u16 * ch, cw, ch);
            fill(buf, rect, bg);
            put(buf, rect, rect.x + (cw - 1) / 2, rect.y + (ch - 1) / 2, &glyph, bold(fg).bg(bg));
        }
    }
}
