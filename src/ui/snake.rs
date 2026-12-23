use super::{
    pixels::{fit_grid, grid, grid_size},
    theme::{CORAL, GOLD, WHITE, caption, mix, pulse, stats},
};
use crate::games::snake::{HEIGHT, Snake, WIDTH};
use ratatui::{Frame, layout::Rect, style::Color, text::Line};

pub const KEYS: &[(&str, &str)] = &[
    ("←↑↓→/wasd", "steer"),
    ("space", "pause"),
    ("r", "restart"),
    ("esc", "library"),
    ("q", "quit"),
];

const HEAD: Color = Color::Rgb(190, 255, 150);
const BODY: Color = Color::Rgb(110, 220, 110);
const TAIL: Color = Color::Rgb(40, 130, 75);
const APPLE: Color = Color::Rgb(255, 90, 90);
const TILE_A: Color = Color::Rgb(26, 30, 38);
const TILE_B: Color = Color::Rgb(31, 36, 45);
const EDGE: Color = Color::Rgb(70, 140, 90);

pub fn status(g: &Snake) -> Line<'static> {
    stats(&[("SCORE", g.score.to_string()), ("LENGTH", g.body.len().to_string())])
}

/// The field scales to the terminal (1 to 4 half-block pixels per cell) on a
/// checkerboard, so positions are easy to read at speed.
pub fn render(frame: &mut Frame, area: Rect, g: &Snake, ms: u64) {
    let (gw, gh) = (WIDTH as u16, HEIGHT as u16);
    let Some((board, scale)) = fit_grid(area, gw, gh, 4) else {
        let (w, h) = grid_size(gw, gh, 1);
        return super::too_small(frame, area, (w + 2, h + 2));
    };
    let caption = if g.over {
        Some(caption("GAME OVER", "r restart", CORAL))
    } else if g.paused {
        Some(caption("PAUSED", "space resume", GOLD))
    } else {
        None
    };
    let block = super::board_block(EDGE, caption);
    let inner = block.inner(board);
    frame.render_widget(block, board);
    // Body segment index on each cell (0 = head).
    let mut seg = vec![usize::MAX; (WIDTH * HEIGHT) as usize];
    for (i, &(x, y)) in g.body.iter().enumerate().rev() {
        if (0..WIDTH).contains(&x) && (0..HEIGHT).contains(&y) {
            seg[(y * WIDTH + x) as usize] = i;
        }
    }
    let len = g.body.len().max(2) as f32;
    let apple = mix(APPLE, WHITE, 0.3 * pulse(ms, 700));
    grid(frame.buffer_mut(), inner, (gw, gh), scale, |x, y| {
        match seg[(y * WIDTH as i32 + x) as usize] {
            0 if g.over => CORAL,
            0 => HEAD,
            usize::MAX if g.food == (x as i16, y as i16) => apple,
            usize::MAX if (x + y) % 2 == 0 => TILE_A,
            usize::MAX => TILE_B,
            i => mix(BODY, TAIL, i as f32 / len),
        }
    });
}
