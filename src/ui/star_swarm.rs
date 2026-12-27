//! The Star Swarm screen, in half-block pixels, 1 to 3 to a game pixel: the
//! drone formation, the asteroids, the ship and its shot, falling bombs,
//! the comet with its tail, and sparks where things are hit, over a field
//! of slowly drifting stars.

use super::{
    pixels::{Canvas, number_width},
    theme::{ACCENT, CORAL, FAINT, GOLD, MUTED, TEXT, WHITE, bold, caption, center, fg, mix, pulse},
};
use crate::games::star_swarm::{COMET_W, COMET_Y, DYING, HEIGHT, LIVES, POINTS_POP, POP, SHIP_W, SHIP_Y, StarSwarm, WIDTH};
use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Stylize},
    text::{Line, Span},
};

pub const KEYS: &[(&str, &str)] = &[
    ("←→/ad", "move"),
    ("space/↑", "fire"),
    ("p", "pause"),
    ("r", "restart"),
    ("esc", "library"),
    ("q", "quit"),
];

const SPACE: Color = Color::Rgb(10, 10, 22);
const STAR: Color = Color::Rgb(120, 125, 170);
const GROUND: Color = Color::Rgb(40, 110, 100);
const SHIP: Color = Color::Rgb(80, 220, 180);
const COCKPIT: Color = Color::Rgb(200, 250, 255);
const SHOT: Color = Color::Rgb(255, 245, 200);
const BOMB: Color = Color::Rgb(255, 110, 90);
const ROCK: Color = Color::Rgb(150, 122, 104);
const ROCK_DARK: Color = Color::Rgb(112, 90, 82);
const COMET: Color = Color::Rgb(255, 220, 140);
/// Each kind of drone's body and its glowing core.
pub const DRONES: [(Color, Color); 3] = [
    (Color::Rgb(255, 100, 220), Color::Rgb(255, 220, 250)),
    (Color::Rgb(90, 190, 255), Color::Rgb(220, 245, 255)),
    (Color::Rgb(170, 235, 80), Color::Rgb(240, 255, 200)),
];
/// Each kind of drone in two poses, 5×4: `#` body, `o` core. A prism with
/// folding fins, a ring whose rim flickers round its eye, and a shard with
/// flicking tips.
pub const SPRITES: [[[&str; 4]; 2]; 3] = [
    [["..#..", ".#o#.", "##o##", "..#.."], ["..#..", ".#o#.", "#.o.#", ".#.#."]],
    [[".###.", "#.o.#", "#...#", ".###."], [".#.#.", "#.o.#", "#...#", ".#.#."]],
    [["##.##", ".#o#.", ".###.", "..#.."], ["#...#", "##o##", ".###.", "..#.."]],
];
const SHIP_ART: [&str; 4] = ["...#...", "..#o#..", ".#####.", "##.#.##"];

/// The wave, lives as hearts, and the score.
pub fn status(g: &StarSwarm) -> Line<'static> {
    let lost = usize::from(LIVES.saturating_sub(g.lives));
    Line::from(vec![
        Span::raw(" "),
        Span::styled("WAVE ", fg(MUTED)),
        Span::styled(g.wave.to_string(), bold(TEXT)),
        Span::styled(" · ", fg(FAINT)),
        Span::styled("♥".repeat(usize::from(g.lives)), bold(CORAL)),
        Span::styled("♥".repeat(lost), fg(FAINT)),
        Span::styled(" · ", fg(FAINT)),
        Span::styled("SCORE ", fg(MUTED)),
        Span::styled(g.score.to_string(), bold(TEXT)),
        Span::raw(" "),
    ])
}

/// Paint `art` at (`x`, `y`) in game pixels, `k` canvas pixels each.
fn sprite(c: &mut Canvas, k: i32, (x, y): (i32, i32), art: &[&str], body: Color, core: Color) {
    for (dy, row) in art.iter().enumerate() {
        for (dx, ch) in row.bytes().enumerate() {
            let color = match ch {
                b'#' => body,
                b'o' => core,
                _ => continue,
            };
            c.rect((x + dx as i32) * k, (y + dy as i32) * k, k, k, color);
        }
    }
}

/// A number from 0 to 1 that looks random, for placing stars and texture.
fn hash(a: i32, b: i32) -> u32 {
    let h = (a as u32).wrapping_mul(0x9E37_79B9) ^ (b as u32).wrapping_mul(0x85EB_CA6B);
    (h ^ h >> 15).wrapping_mul(0x2C1B_3C6D) >> 8
}

pub fn render(frame: &mut Frame, area: Rect, g: &StarSwarm, ms: u64) {
    let fits = |k: u16| center(area, WIDTH as u16 * k, (HEIGHT as u16 * k).div_ceil(2));
    let Some((board, k)) = [3, 2, 1].into_iter().find_map(|k| fits(k).map(|r| (r, k as i32))) else {
        return super::too_small(frame, area, (WIDTH as u16, (HEIGHT as u16).div_ceil(2)));
    };
    let mut c = Canvas::new(board);
    let px = |c: &mut Canvas, x: i32, y: i32, color: Color| c.rect(x * k, y * k, k, k, color);
    c.rect(0, 0, c.w, c.h, SPACE);
    // Stars drift down, slowly.
    let drift = (ms / 400) as i32;
    for y in 0..HEIGHT - 1 {
        for x in 0..WIDTH {
            let n = hash(x, y - drift);
            if n.is_multiple_of(53) {
                px(&mut c, x, y, mix(SPACE, STAR, 0.3 + (n % 7) as f32 * 0.1));
            }
        }
    }
    for x in 0..WIDTH {
        px(&mut c, x, HEIGHT - 1, GROUND);
    }
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            if g.rock_at(x, y) {
                px(&mut c, x, y, if hash(x, y).is_multiple_of(3) { ROCK_DARK } else { ROCK });
            }
        }
    }
    for (r, col) in g.drones() {
        let kind = StarSwarm::kind(r);
        let (body, core) = DRONES[kind];
        let core = mix(core, body, 0.4 * pulse(ms + col as u64 * 90, 900));
        sprite(&mut c, k, g.drone_at(r, col), &SPRITES[kind][usize::from(g.frame)], body, core);
    }
    if let Some(comet) = g.comet {
        let head = comet.x.round() as i32;
        for i in 0..COMET_W {
            // The head leads, the tail fades behind it.
            let x = if comet.dir > 0.0 { head + COMET_W - 1 - i } else { head + i };
            let color = mix(COMET, SPACE, i as f32 / COMET_W as f32);
            px(&mut c, x, COMET_Y, color);
            if i < 2 {
                px(&mut c, x, COMET_Y + 1, color);
            }
        }
    }
    if let Some((x, y)) = g.shot {
        for dy in 0..3 {
            px(&mut c, x as i32, y.floor() as i32 + dy, SHOT);
        }
    }
    for &(x, y) in &g.bombs {
        let wiggle = i32::from((y as i32 / 2) % 2 == 0);
        px(&mut c, x as i32, y.floor() as i32 - 1, mix(BOMB, SPACE, 0.4));
        px(&mut c, x as i32 + wiggle - 1 + i32::from(wiggle == 0), y.floor() as i32, BOMB);
    }
    let left = (g.ship - SHIP_W as f32 / 2.0).round() as i32;
    match g.hit {
        // The ship flickers as it breaks up.
        Some(t) if t < DYING * 0.6 && (ms / 90).is_multiple_of(2) => {
            sprite(&mut c, k, (left, SHIP_Y), &SHIP_ART, CORAL, GOLD);
        }
        Some(_) => {}
        None => sprite(&mut c, k, (left, SHIP_Y), &SHIP_ART, SHIP, COCKPIT),
    }
    for p in &g.pops {
        match p.points {
            Some(points) => {
                let fade = mix(GOLD, SPACE, p.age / POINTS_POP);
                let w = number_width(points, 1);
                c.number(p.x as i32 * k - w / 2, (p.y as i32 + 2) * k, points, 1, fade);
            }
            None => {
                let reach = 1.0 + p.age / POP * 4.0;
                let fade = mix(WHITE, GOLD, p.age / POP);
                for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (0.0, -1.4), (0.0, 1.4)] {
                    px(&mut c, (p.x + dx * reach) as i32, (p.y + dy * reach * 0.7) as i32, fade);
                }
            }
        }
    }
    let buf = frame.buffer_mut();
    c.draw(buf, board);
    let state = if g.over && g.best == g.score && g.score > 0 {
        Some(caption("NEW BEST", "r play again", GOLD))
    } else if g.over {
        Some(caption("GAME OVER", "r play again", CORAL))
    } else if g.paused {
        Some(caption("PAUSED", "p resume", GOLD))
    } else if g.warmup > 0.0 {
        Some(caption(&format!("WAVE {}", g.wave), "get ready", ACCENT))
    } else {
        None
    };
    if let Some(line) = state {
        let w = line.width() as u16;
        // Between the formation and the asteroids.
        let y = board.y + ((30 * k) / 2) as u16;
        if w <= board.width {
            buf.set_line(board.x + (board.width - w) / 2, y, &line.bg(SPACE), w);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::star_swarm::{DRONE_H, DRONE_W, SHIP_H};
    use ratatui::{Terminal, backend::TestBackend, buffer::Buffer};

    fn screen(g: &StarSwarm, w: u16, h: u16) -> Buffer {
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| render(f, f.area(), g, 0)).unwrap();
        t.backend().buffer().clone()
    }

    fn text(buf: &Buffer) -> String {
        buf.content().iter().map(|c| c.symbol()).collect()
    }

    fn has(buf: &Buffer, color: Color) -> bool {
        buf.content().iter().any(|c| c.fg == color || c.bg == color)
    }

    #[test]
    fn sprites_are_five_by_four() {
        for art in SPRITES.iter().flatten() {
            assert!(art.iter().all(|row| row.len() == DRONE_W as usize) && art.len() == DRONE_H as usize);
        }
        assert!(SHIP_ART.iter().all(|row| row.len() == SHIP_W as usize) && SHIP_ART.len() == SHIP_H as usize);
    }

    #[test]
    fn the_field_fits_inside_an_80_by_24_terminal() {
        let g = StarSwarm::seeded(1);
        let buf = screen(&g, 78, 22);
        assert!(!text(&buf).contains("too small"));
        assert!(DRONES.iter().all(|&(body, _)| has(&buf, body)) && has(&buf, SHIP) && has(&buf, ROCK));
        assert!(text(&buf).contains("WAVE 1"));
        assert!(text(&screen(&g, 75, 22)).contains("too small"));
    }

    #[test]
    fn the_end_of_the_game_says_so() {
        let mut g = StarSwarm::seeded(1);
        (g.over, g.lives, g.score, g.best) = (true, 0, 40, 90);
        assert!(text(&screen(&g, 78, 22)).contains("GAME OVER"));
        g.best = 40;
        assert!(text(&screen(&g, 78, 22)).contains("NEW BEST"));
    }
}
