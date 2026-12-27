//! A top-down road with grassy medians and a chicken that hops above its shadow.

use super::{
    pixels::Canvas,
    theme::{ACCENT, CORAL, GOLD, caption, center, mix, stats},
};
use crate::games::chicken_hope::{Car, ChickenHope, HEIGHT, Phase, WIDTH};
use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Stylize},
    text::Line,
};

pub const KEYS: &[(&str, &str)] = &[
    ("↑↓←→ / WASD", "hop"),
    ("space", "forward"),
    ("p", "pause"),
    ("r", "restart"),
    ("esc", "library"),
    ("q", "quit"),
];

const TILE: i32 = 4;
const VERGE: i32 = 2;
const BOARD_W: u16 = (WIDTH * TILE + VERGE * 2) as u16;
const BOARD_H: u16 = (HEIGHT * TILE / 2) as u16;
pub(super) const GRASS: Color = Color::Rgb(34, 86, 63);
const DARK_GRASS: Color = Color::Rgb(24, 63, 49);
const LEAF: Color = Color::Rgb(75, 128, 79);
pub(super) const ROAD: Color = Color::Rgb(48, 52, 65);
const CURB: Color = Color::Rgb(79, 84, 92);
const STRIPE: Color = Color::Rgb(104, 110, 123);
const LIGHT: Color = Color::Rgb(255, 235, 170);
const GLASS: Color = Color::Rgb(41, 91, 107);
const RUBBER: Color = Color::Rgb(26, 28, 40);
pub(super) const FEATHERS: Color = Color::Rgb(255, 246, 209);
const WING: Color = Color::Rgb(221, 188, 131);
pub(super) const BEAK: Color = Color::Rgb(255, 173, 61);
pub(super) const COMB: Color = Color::Rgb(244, 88, 82);
pub(super) const CAR_COLORS: [Color; 4] = [
    Color::Rgb(247, 110, 103),
    Color::Rgb(244, 179, 83),
    Color::Rgb(93, 195, 228),
    Color::Rgb(178, 139, 231),
];

pub fn status(game: &ChickenHope) -> Line<'static> {
    stats(&[
        ("CROSSED", game.score.to_string()),
        ("BEST", game.best.to_string()),
        ("LIVES", game.lives.to_string()),
    ])
}

struct Board {
    canvas: Canvas,
    scale: i32,
}

impl Board {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        let k = self.scale;
        self.canvas.rect(x * k, y * k, w * k, h * k, color);
    }

    fn terrain(&mut self) {
        let width = WIDTH * TILE;
        for row in 0..HEIGHT {
            let y = row * TILE;
            if row % 2 == 1 {
                self.rect(0, y, BOARD_W as i32, TILE, DARK_GRASS);
                self.rect(VERGE, y, width, TILE, ROAD);
                self.rect(VERGE, y, width, 1, CURB);
                self.rect(VERGE, y + TILE - 1, width, 1, CURB);
                for x in (VERGE + 3..width).step_by(8) {
                    self.rect(x, y + 2, 3, 1, STRIPE);
                }
            } else {
                self.rect(0, y, BOARD_W as i32, TILE, GRASS);
                self.rect(0, y + TILE - 1, BOARD_W as i32, 1, DARK_GRASS);
                for col in 0..WIDTH {
                    let x = VERGE + col * TILE;
                    let tuft = (col * 7 + row * 3) % 11;
                    if tuft < 5 {
                        self.rect(x + 1, y + 2, 2, 1, LEAF);
                        self.rect(x + 2, y + 1, 1, 1, if tuft == 0 { GOLD } else { LEAF });
                    }
                }
            }
        }
        for x in VERGE..VERGE + width {
            let light = (x - VERGE) % 2 == 0;
            self.rect(x, TILE - 1, 1, 1, if light { LIGHT } else { DARK_GRASS });
        }
        let nest = VERGE + width / 2 - 4;
        self.rect(nest, (HEIGHT - 1) * TILE + 2, 8, 1, WING);
        self.rect(nest + 1, HEIGHT * TILE - 1, 6, 1, Color::Rgb(138, 89, 60));
    }

    fn vehicle(&mut self, car: &Car, row: i32, rightward: bool) {
        let left = VERGE + (car.x * TILE as f32).round() as i32;
        let width = (car.width * TILE as f32).round() as i32;
        let y = row * TILE;
        let body = CAR_COLORS[car.color];
        // Clip each part at the road edge as the vehicle comes into view.
        let mut part = |x: i32, dy, w: i32, color| {
            let x = if rightward {
                left + x
            } else {
                left + width - x - w
            };
            let first = x.max(VERGE);
            let last = (x + w).min(VERGE + WIDTH * TILE);
            self.rect(first, y + dy, (last - first).max(0), 1, color);
        };
        part(1, 0, width - 2, mix(body, LIGHT, 0.25));
        part(0, 1, width, body);
        part(0, 2, width, mix(body, RUBBER, 0.27));
        part(width - 4, 1, 2, GLASS);
        part(1, 3, 2, RUBBER);
        part(width - 3, 3, 2, RUBBER);
        part(width - 1, 2, 1, LIGHT);
        part(0, 2, 1, COMB);
    }

    fn chicken(&mut self, game: &ChickenHope) {
        let (x, y, lift) = game.pose();
        let cx = VERGE + (x * TILE as f32).round() as i32 + TILE / 2;
        let feet = (y * TILE as f32).round() as i32 + TILE - 1;
        self.rect(cx - 2, feet, 4, 1, RUBBER);
        let bottom = feet - (lift * 2.0).round() as i32;
        let art = [".rr..", ".fef.", "ffwfb", ".bfb."];
        let hit = matches!(game.phase, Phase::Hit | Phase::Over);
        for (row, line) in art.into_iter().enumerate() {
            for (col, pixel) in line.bytes().enumerate() {
                let color = match pixel {
                    b'f' => {
                        if hit {
                            CORAL
                        } else {
                            FEATHERS
                        }
                    }
                    b'w' => WING,
                    b'r' => COMB,
                    b'b' => BEAK,
                    b'e' => RUBBER,
                    _ => continue,
                };
                let dx = col as i32 - 2;
                let dx = if game.facing_left { -dx } else { dx };
                self.rect(cx + dx, bottom - 3 + row as i32, 1, 1, color);
            }
        }
    }
}

pub fn render(frame: &mut Frame, area: Rect, game: &ChickenHope) {
    let Some((board, scale)) = (1..=3)
        .rev()
        .find_map(|scale| center(area, BOARD_W * scale, BOARD_H * scale).map(|r| (r, scale)))
    else {
        return super::too_small(frame, area, (BOARD_W, BOARD_H));
    };
    let mut drawing = Board {
        canvas: Canvas::new(board),
        scale: i32::from(scale),
    };
    drawing.terrain();
    for lane in &game.lanes {
        for car in &lane.cars {
            drawing.vehicle(car, lane.row, lane.direction > 0.0);
        }
    }
    drawing.chicken(game);
    let buf = frame.buffer_mut();
    drawing.canvas.draw(buf, board);

    let line = match game.phase {
        Phase::Over => caption("GAME OVER", "r retry", CORAL),
        Phase::Hit => caption("WATCH THE TRAFFIC", "back to the nest", CORAL),
        Phase::Cleared => caption("SAFE CROSSING +1", "faster traffic ahead", GOLD),
        Phase::Ready => caption("READY", "↑ or space to hop", ACCENT),
        Phase::Crossing if game.paused => caption("PAUSED", "p resume", GOLD),
        Phase::Crossing => return,
    };
    let line = line.bg(Color::Rgb(22, 29, 34));
    let width = line.width() as u16;
    buf.set_line(
        board.x + (board.width - width) / 2,
        board.y + board.height / 2,
        &line,
        width,
    );
}
