use super::{
    pixels::{Canvas, number_width},
    theme::{CORAL, FAINT, GOLD, caption, mix, stats},
};
use crate::games::pong::{Pong, Result, Side};
use ratatui::{Frame, layout::Rect, style::Color, text::Line};

const KEYS: &[(&str, &str)] = &[
    ("w/s", "left"),
    ("↑/↓", "right"),
    ("space", "pause"),
    ("r", "restart"),
    ("esc", "library"),
    ("q", "quit"),
];
const KEYS_VS_CPU: &[(&str, &str)] = &[
    ("w/s or ↑/↓", "move"),
    ("space", "pause"),
    ("r", "restart"),
    ("esc", "library"),
    ("q", "quit"),
];

pub fn keys(g: &Pong) -> &'static [(&'static str, &'static str)] {
    if g.cpu.is_some() { KEYS_VS_CPU } else { KEYS }
}

const BALL: Color = Color::Rgb(250, 215, 90);
const PADDLE: Color = Color::Rgb(235, 238, 250);
const NET: Color = Color::Rgb(66, 68, 88);
const SCORE: Color = Color::Rgb(70, 74, 98);
/// The CPU's paddle is tinted so the player can tell which one is theirs.
const CPU_PADDLE: Color = Color::Rgb(255, 160, 150);
/// The game's own coordinate space.
const GAME_W: f32 = 80.0;
const GAME_H: f32 = 24.0;
const MIN: (u16, u16) = (32, 12);

pub fn status(g: &Pong) -> Line<'static> {
    let [left, right] = names(g);
    stats(&[
        (left, g.left_score.to_string()),
        (right, g.right_score.to_string()),
        ("FIRST TO", "5".into()),
    ])
}

/// What to call the left and right players.
fn names(g: &Pong) -> [&'static str; 2] {
    match g.cpu {
        None => ["LEFT", "RIGHT"],
        Some((Side::Left, _)) => ["CPU", "YOU"],
        Some((Side::Right, _)) => ["YOU", "CPU"],
    }
}

/// The court fills the screen. Paddles and ball are drawn in half-block pixels
/// so they move in half-row steps, behind big block-digit scores.
pub fn render(frame: &mut Frame, area: Rect, g: &Pong) {
    if area.width < MIN.0 || area.height < MIN.1 {
        return super::too_small(frame, area, MIN);
    }
    let winner = match g.result {
        Result::Playing => None,
        Result::LeftWon => Some(Side::Left),
        Result::RightWon => Some(Side::Right),
    };
    let caption = match (winner, g.cpu) {
        (None, _) if g.paused => Some(caption("PAUSED", "space resume", GOLD)),
        (None, _) => None,
        (Some(w), Some((cpu, _))) if w == cpu => Some(caption("CPU WINS", "r rematch", CORAL)),
        (Some(_), Some(_)) => Some(caption("YOU WIN", "r rematch", GOLD)),
        (Some(Side::Left), None) => Some(caption("LEFT PLAYER WINS", "r rematch", GOLD)),
        (Some(Side::Right), None) => Some(caption("RIGHT PLAYER WINS", "r rematch", CORAL)),
    };
    let block = super::board_block(FAINT, caption);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let mut cv = Canvas::new(inner);
    let (pw, ph) = (cv.w as f32, cv.h as f32);
    let sx = |x: f32| (x / GAME_W * pw).floor() as i32;
    let sy = |y: f32| y / GAME_H * ph;
    for y in (0..cv.h).filter(|y| y % 4 < 2) {
        cv.set(cv.w / 2, y, NET);
    }
    let scale = if cv.h >= 40 { 2 } else { 1 };
    let (l, r) = (g.left_score as u32, g.right_score as u32);
    cv.number(cv.w / 2 - 3 * scale - number_width(l, scale), 2 * scale, l, scale, SCORE);
    cv.number(cv.w / 2 + 3 * scale + 1, 2 * scale, r, scale, SCORE);
    // Paddles sit just behind the x where the game bounces the ball (4 and 76).
    // Their length is fixed so they do not flicker a pixel longer as they move.
    let length = sy(4.0).round() as i32;
    for (side, x, y) in [(Side::Left, 3.0, g.left_y), (Side::Right, 77.0, g.right_y)] {
        let top = sy(y - 2.0).round() as i32;
        let color = if g.cpu.is_some_and(|(cpu, _)| cpu == side) { mix(PADDLE, CPU_PADDLE, 0.8) } else { PADDLE };
        cv.rect(sx(x), top, 1, length, color);
    }
    let size = (cv.h / 30).max(1);
    cv.rect(sx(g.ball_x), sy(g.ball_y) as i32 - size / 2, size, size, BALL);
    cv.draw(frame.buffer_mut(), inner);
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn renders_inside_a_wide_terminal() {
        let mut terminal = Terminal::new(TestBackend::new(97, 48)).unwrap();
        terminal
            .draw(|frame| {
                let area = Rect::new(1, 1, 95, 46);
                render(frame, area, &Pong::default());
            })
            .unwrap();
    }
}
