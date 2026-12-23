use super::{
    pixels::{fit_grid, grid, grid_size},
    theme::{CORAL, caption, mix, stats},
};
use crate::games::tetris::Tetris;
use ratatui::{
    Frame,
    layout::{Rect, Size},
    style::Color,
    text::Line,
};

pub const KEYS: &[(&str, &str)] = &[
    ("←/→", "move"),
    ("↑/space", "rotate"),
    ("↓", "drop"),
    ("r", "restart"),
    ("esc", "library"),
    ("q", "quit"),
];

/// Piece colours in the order of the game's shapes: I O T S Z J L.
const PIECES: [Color; 7] = [
    Color::Rgb(90, 210, 230),
    Color::Rgb(240, 210, 90),
    Color::Rgb(190, 120, 255),
    Color::Rgb(120, 220, 110),
    Color::Rgb(240, 100, 110),
    Color::Rgb(90, 130, 240),
    Color::Rgb(245, 160, 80),
];
const STACK_TOP: Color = Color::Rgb(130, 150, 210);
const STACK_BOTTOM: Color = Color::Rgb(62, 74, 124);
const LANE_A: Color = Color::Rgb(24, 26, 36);
const LANE_B: Color = Color::Rgb(28, 30, 42);
const EDGE: Color = Color::Rgb(130, 100, 210);

pub fn status(g: &Tetris) -> Line<'static> {
    stats(&[("SCORE", g.score.to_string())])
}

/// A well as tall as the terminal at 2×2 pixels a cell, half as wide as it
/// is tall (at least 10 wide), and never smaller than the small well.
pub fn full_screen(term: Size) -> (usize, usize) {
    let h = term.height.saturating_sub(4).max(16);
    let w = (h / 2).max(10).min(term.width.saturating_sub(4) / 2).max(8);
    (w as usize, h as usize)
}

/// The well scales to the terminal. The falling piece wears its colour, the
/// settled stack a blue gradient, and faint lanes mark the columns.
pub fn render(frame: &mut Frame, area: Rect, g: &Tetris) {
    let (gw, gh) = (g.width as u16, g.height as u16);
    let Some((board, scale)) = fit_grid(area, gw, gh, 4) else {
        let (w, h) = grid_size(gw, gh, 1);
        return super::too_small(frame, area, (w + 2, h + 2));
    };
    let caption = g.over.then(|| caption("GAME OVER", "r restart", CORAL));
    let block = super::board_block(EDGE, caption);
    let inner = block.inner(board);
    frame.render_widget(block, board);
    let falling = g.cells_now();
    grid(frame.buffer_mut(), inner, (gw, gh), scale, |x, y| {
        if !g.over && falling.contains(&(x, y)) {
            shade(PIECES[g.piece % 7], x, y)
        } else if g.board[y as usize][x as usize] {
            shade(mix(STACK_TOP, STACK_BOTTOM, y as f32 / (g.height - 1) as f32), x, y)
        } else if x % 2 == 0 {
            LANE_A
        } else {
            LANE_B
        }
    });
}

/// Darken alternate cells slightly so blocks read as separate squares.
fn shade(c: Color, x: i32, y: i32) -> Color {
    if (x + y) % 2 == 0 { c } else { mix(c, Color::Rgb(0, 0, 0), 0.14) }
}
