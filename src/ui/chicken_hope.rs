//! A top-down road with grassy medians and a chicken that hops above its shadow.

use super::{
    pixels::Canvas,
    theme::{CORAL, GOLD, caption, center, mix, stats},
};
use crate::games::chicken_hope::{Car, ChickenHope, HEIGHT, WIDTH};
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
        self.canvas.rect(x, y, w * k, h * k, color);
    }

    fn terrain(&mut self, top: i32, offset: i32) {
        let width = WIDTH * TILE;
        let k = self.scale;
        for row in top - HEIGHT + 1..=top + 1 {
            let y = (top - row) * TILE * k + offset;
            if row > 0 && row % 2 == 1 {
                self.rect(0, y, BOARD_W as i32, TILE, DARK_GRASS);
                self.rect(VERGE * k, y, width, TILE, ROAD);
                self.rect(VERGE * k, y, width, 1, CURB);
                self.rect(VERGE * k, y + (TILE - 1) * k, width, 1, CURB);
                for x in (VERGE + 3..width).step_by(8) {
                    self.rect(x * k, y + 2 * k, 3, 1, STRIPE);
                }
            } else {
                self.rect(0, y, BOARD_W as i32, TILE, GRASS);
                self.rect(0, y + (TILE - 1) * k, BOARD_W as i32, 1, DARK_GRASS);
                for col in 0..WIDTH {
                    let x = VERGE + col * TILE;
                    let tuft = (col * 7 + row.rem_euclid(11) * 3) % 11;
                    if tuft < 5 {
                        self.rect((x + 1) * k, y + 2 * k, 2, 1, LEAF);
                        self.rect(
                            (x + 2) * k,
                            y + k,
                            1,
                            1,
                            if tuft == 0 { GOLD } else { LEAF },
                        );
                    }
                }
            }
        }
        if top < HEIGHT {
            let y = top * TILE * k + offset;
            let nest = (VERGE + width / 2 - 4) * k;
            self.rect(nest, y + 2 * k, 8, 1, WING);
            self.rect(nest + k, y + 3 * k, 6, 1, Color::Rgb(138, 89, 60));
        }
    }

    fn vehicle(&mut self, car: &Car, y: i32, rightward: bool) {
        let k = self.scale;
        let left = (VERGE as f32 + car.x * TILE as f32) * k as f32;
        let width = (car.width * TILE as f32).round() as i32;
        let body = CAR_COLORS[car.color];
        // Blend the two moving edges so a car can move between columns.
        let mut part = |x: i32, dy, w: i32, color| {
            let x = if rightward { x } else { width - x - w };
            let start = left + (x * k) as f32;
            let end = start + (w * k) as f32;
            let first = (start.floor() as i32).max(VERGE * k);
            let last = (end.ceil() as i32).min((VERGE + WIDTH * TILE) * k);
            for px in first..last {
                let coverage = end.min(px as f32 + 1.0) - start.max(px as f32);
                for py in y + dy * k..y + (dy + 1) * k {
                    let pixel = if coverage < 1.0 {
                        self.canvas
                            .get(px, py)
                            .map_or(color, |under| mix(under, color, coverage))
                    } else {
                        color
                    };
                    self.canvas.set(px, py, pixel);
                }
            }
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

    fn blend_scroll(&mut self, rows: i32, fraction: f32) {
        // The scenery starts one pixel below the viewport while blending.
        // Sample both adjacent rows before overwriting the upper one.
        for y in 0..rows {
            for x in 0..self.canvas.w {
                if let (Some(upper), Some(lower)) =
                    (self.canvas.get(x, y), self.canvas.get(x, y + 1))
                    && upper != lower
                {
                    self.canvas.set(x, y, mix(lower, upper, fraction));
                }
            }
        }
    }

    fn chicken(&mut self, game: &ChickenHope) {
        let (x, y, lift) = game.pose();
        let k = self.scale;
        let cx = (VERGE + TILE / 2) * k + (x * (TILE * k) as f32).round() as i32;
        let feet = (y * (TILE * k) as f32).round() as i32 + (TILE - 1) * k;
        self.rect(cx - 2 * k, feet, 4, 1, RUBBER);
        let bottom = feet - (lift * (2 * k) as f32).round() as i32;
        let art = [".rr..", ".fef.", "ffwfb", ".bfb."];
        let hit = game.recovering();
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
                self.rect(cx + dx * k, bottom + (row as i32 - 3) * k, 1, 1, color);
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
    let scale = i32::from(scale);
    let top = game.top_row();
    let row_height = TILE * scale;
    let scroll = game.scroll() * row_height as f32;
    let fraction = scroll.fract();
    let blend = fraction > 0.0;
    let offset = scroll.floor() as i32 + i32::from(blend);
    let mut drawing = Board {
        canvas: Canvas::new(Rect {
            height: board.height + u16::from(blend),
            ..board
        }),
        scale,
    };
    drawing.terrain(top, offset);
    for lane in &game.lanes {
        let y = (top - lane.row) * row_height + offset;
        for car in &lane.cars {
            drawing.vehicle(car, y, lane.direction > 0.0);
        }
    }
    if blend {
        drawing.blend_scroll(i32::from(board.height) * 2, fraction);
    }
    drawing.chicken(game);
    let buf = frame.buffer_mut();
    drawing.canvas.draw(buf, board);

    let line = if game.paused {
        caption("PAUSED", "p resume", GOLD)
    } else if game.recovering() && game.lives == 0 {
        caption("OUT OF LIVES", "new run starting", CORAL)
    } else if game.recovering() {
        caption("HIT", "back to the last median", CORAL)
    } else {
        return;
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
