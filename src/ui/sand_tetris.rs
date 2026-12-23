use super::{
    pixels::{fit_grid, grid, grid_size},
    theme::{CORAL, WHITE, caption, mix, stats},
};
use crate::games::sand_tetris::{GRAIN, Grain, SandTetris};
use ratatui::{Frame, layout::Rect, style::Color, text::Line};

pub const KEYS: &[(&str, &str)] = &[
    ("←/→", "move"),
    ("↑/space", "rotate"),
    ("↓", "drop"),
    ("r", "restart"),
    ("esc", "library"),
    ("q", "quit"),
];

/// Sand colours: yellow, coral, teal and blue.
pub const SAND: [Color; 4] = [
    Color::Rgb(236, 196, 100),
    Color::Rgb(236, 108, 96),
    Color::Rgb(70, 196, 176),
    Color::Rgb(96, 136, 236),
];
const LANE_A: Color = Color::Rgb(24, 26, 36);
const LANE_B: Color = Color::Rgb(28, 30, 42);
const EDGE: Color = Color::Rgb(222, 184, 135);

pub fn status(g: &SandTetris) -> Line<'static> {
    stats(&[("SCORE", g.score.to_string())])
}

/// A grain's colour, in one of a few tones so sand looks grainy.
pub fn grain_color(g: Grain) -> Color {
    mix(SAND[g.color as usize % SAND.len()], Color::Rgb(0, 0, 0), g.shade as f32 * 0.07)
}

/// One pixel per grain, or 2×2 in a big terminal. Faint lanes mark the block
/// columns the piece moves along, and a clear flashes white before it goes.
pub fn render(frame: &mut Frame, area: Rect, g: &SandTetris) {
    let (gw, gh) = (g.width as u16, g.height as u16);
    let Some((board, scale)) = fit_grid(area, gw, gh, 2) else {
        let (w, h) = grid_size(gw, gh, 1);
        return super::too_small(frame, area, (w + 2, h + 2));
    };
    let caption = g.over.then(|| caption("GAME OVER", "r restart", CORAL));
    let block = super::board_block(EDGE, caption);
    let inner = block.inner(board);
    frame.render_widget(block, board);
    let w = g.width;
    let mut piece = vec![None; w * g.height];
    if !g.over {
        for (x, y, grain) in g.piece_grains() {
            if (0..w as i32).contains(&x) && (0..g.height as i32).contains(&y) {
                piece[y as usize * w + x as usize] = Some(grain);
            }
        }
    }
    let mut clearing = vec![false; w * g.height];
    for &(x, y) in &g.clearing {
        clearing[y * w + x] = true;
    }
    let lit = (g.flash / 3) % 2 == 1;
    grid(frame.buffer_mut(), inner, (gw, gh), scale, |x, y| {
        let i = y as usize * w + x as usize;
        if let Some(grain) = piece[i] {
            grain_color(grain)
        } else if let Some(grain) = g.sand[y as usize][x as usize] {
            if clearing[i] && lit { WHITE } else { grain_color(grain) }
        } else if (x / GRAIN) % 2 == 0 {
            LANE_A
        } else {
            LANE_B
        }
    });
}
