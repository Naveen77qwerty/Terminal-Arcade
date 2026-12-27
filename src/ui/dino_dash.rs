//! The Dino Dash screen, in half-block pixels: a night sky with a ringed
//! planet over two rows of dunes, which scroll slower than the ground so
//! they seem far off. The dino, the crystals and the drones are drawn from
//! simple shapes, so they look the same at any scale.

use super::{
    pixels::Canvas,
    theme::{ACCENT, CORAL, GOLD, caption, mix},
};
use crate::games::dino_dash::{DUCK, DinoDash, Kind, DINO_W, DINO_X, STAND};
use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Stylize},
    text::Line,
};

pub const KEYS: &[(&str, &str)] = &[
    ("↑/space", "jump"),
    ("↓", "duck"),
    ("p", "pause"),
    ("r", "restart"),
    ("esc", "library"),
    ("q", "quit"),
];

/// The least width of the world on screen, in units, so obstacles show in
/// time to react.
pub const VIEW: f32 = 76.0;
/// The units drawn above the ground, room for the dino at the top of a
/// jump, and below it.
pub const ABOVE: f32 = 27.0;
pub const BELOW: f32 = 3.0;

const SKY_TOP: Color = Color::Rgb(12, 10, 28);
const SKY_LOW: Color = Color::Rgb(50, 26, 64);
const STAR: Color = Color::Rgb(220, 220, 245);
const PLANET: Color = Color::Rgb(240, 180, 140);
const PLANET_SHADE: Color = Color::Rgb(170, 110, 110);
const RING: Color = Color::Rgb(200, 150, 200);
const FAR: Color = Color::Rgb(40, 24, 58);
const FAR_RIM: Color = Color::Rgb(72, 44, 94);
const NEAR: Color = Color::Rgb(58, 34, 72);
const NEAR_RIM: Color = Color::Rgb(98, 60, 112);
const HORIZON: Color = Color::Rgb(240, 170, 110);
const SAND: Color = Color::Rgb(44, 28, 46);
const PEBBLE: Color = Color::Rgb(96, 64, 90);
const DUST: Color = Color::Rgb(200, 160, 140);
const BODY: Color = Color::Rgb(144, 235, 108);
const BELLY: Color = Color::Rgb(252, 220, 133);
const SCALES: Color = Color::Rgb(61, 151, 110);
const PUPIL: Color = Color::Rgb(28, 28, 43);
const CRYSTAL: Color = Color::Rgb(255, 110, 230);
const CRYSTAL_CORE: Color = Color::Rgb(120, 40, 140);
const DRONE: Color = Color::Rgb(255, 165, 80);
const EYE: Color = Color::Rgb(255, 60, 70);
const MAST: Color = Color::Rgb(124, 126, 150);
const ROTOR: Color = Color::Rgb(190, 192, 210);

pub fn status(g: &DinoDash) -> Line<'static> {
    super::theme::stats(&[("SCORE", g.score().to_string()), ("BEST", g.best.to_string())])
}

/// How the world maps onto a canvas: `f` pixels a unit, the pixel row just
/// below the ground's surface, and whether to paint the sky and the sand
/// or leave them clear.
#[derive(Clone, Copy)]
pub struct View {
    pub f: f32,
    pub ground: i32,
    pub sky: bool,
}

impl View {
    /// The pixel row of a height off the ground.
    fn row(self, y: f32) -> f32 {
        self.ground as f32 - y * self.f
    }
}

/// The pixels, from and up to, whose centres lie between `a` and `b`; at
/// least one, so thin parts never vanish.
fn span(a: f32, b: f32) -> (i32, i32) {
    let (lo, hi) = ((a - 0.5).ceil() as i32, (b - 0.5).ceil() as i32);
    if hi > lo {
        (lo, hi)
    } else {
        let mid = ((a + b) / 2.0).floor() as i32;
        (mid, mid + 1)
    }
}

/// Fill the box from (`x0`, `y0`) to (`x1`, `y1`) in units.
fn block(c: &mut Canvas, v: View, (x0, y0): (f32, f32), (x1, y1): (f32, f32), color: Color) {
    let (left, right) = span(x0 * v.f, x1 * v.f);
    let (top, bottom) = span(v.row(y1), v.row(y0));
    c.rect(left, top, right - left, bottom - top, color);
}

fn disc(c: &mut Canvas, v: View, (cx, cy): (f32, f32), r: f32, color: Color) {
    let (left, right) = span((cx - r) * v.f, (cx + r) * v.f);
    let (top, bottom) = span(v.row(cy + r), v.row(cy - r));
    for py in top..bottom {
        for px in left..right {
            let dx = (px as f32 + 0.5) / v.f - cx;
            let dy = (v.ground as f32 - py as f32 - 0.5) / v.f - cy;
            if dx * dx + dy * dy <= r * r {
                c.set(px, py, color);
            }
        }
    }
    c.set((cx * v.f).floor() as i32, v.row(cy).floor() as i32, color);
}

/// A crystal standing on the ground from `x0` to `x1`, its tip `h` up at
/// `tip`: bright along its edges round a dark core.
fn spike(c: &mut Canvas, v: View, (x0, x1): (f32, f32), tip: f32, h: f32, edge: Color, core: Color) {
    let (top, bottom) = span(v.row(h), v.row(0.0));
    for py in top..bottom {
        let y = (v.ground as f32 - py as f32 - 0.5) / v.f;
        let t = (1.0 - y / h).clamp(0.0, 1.0);
        let (left, right) = span((tip - (tip - x0) * t) * v.f, (tip + (x1 - tip) * t) * v.f);
        for px in left..right {
            let rim = py == top || px == left || px == right - 1;
            c.set(px, py, if rim { edge } else { core });
        }
    }
}

/// A number from 0 to 1 that looks random, for placing stars and pebbles.
fn hash(a: i64, b: i64) -> u64 {
    let mut h = (a as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (b as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    h ^= h >> 31;
    h.wrapping_mul(0x94D0_49BB_1331_11EB) >> 33
}

/// The height of a dune row at `x` units along the world.
fn dune(x: f32, far: bool) -> f32 {
    if far {
        8.0 + 3.0 * (x / 23.0).sin() + 1.6 * (x / 8.7 + 1.0).sin()
    } else {
        3.2 + 2.0 * (x / 13.0 + 2.0).sin() + (x / 5.1).sin()
    }
}

/// Draw the world: sky, planet and stars, the dunes, the ground, the
/// obstacles and the dino. `tint` adjusts every colour, so a library card
/// can dim it.
pub fn draw(c: &mut Canvas, v: View, g: &DinoDash, ms: u64, tint: impl Fn(Color) -> Color) {
    let (w, h, f, ground) = (c.w, c.h, v.f, v.ground);
    if v.sky {
        for py in 0..ground.min(h) {
            let sky = tint(mix(SKY_TOP, SKY_LOW, py as f32 / ground as f32));
            c.rect(0, py, w, 1, sky);
        }
        c.rect(0, ground + 1, w, h - ground - 1, tint(SAND));
    }
    // Stars drift by slowly and twinkle.
    let drift = (g.distance * 0.03 * f) as i64;
    let starry = (v.row(dune(0.0, true) + 5.0)) as i32;
    for py in 0..starry.min(ground) {
        for px in 0..w {
            let n = hash(px as i64 + drift, py as i64);
            if n.is_multiple_of(131) {
                let dim = (n / 131 + ms / 400).is_multiple_of(7);
                c.set(px, py, tint(if dim { SKY_LOW } else { mix(SKY_LOW, STAR, 0.25 + (n % 5) as f32 * 0.12) }));
            }
        }
    }
    // A ringed planet low in the sky, when there is room for it.
    if 3.5 * f >= 2.0 {
        // Its centre in units across and down from the top.
        let (cx, cy) = (w as f32 * 0.8 / f, ground as f32 / f - 21.0);
        for py in 0..ground {
            for px in 0..w {
                let dx = (px as f32 + 0.5) / f - cx;
                let dy = (py as f32 + 0.5) / f - cy;
                let inside = dx * dx + dy * dy <= 3.5 * 3.5;
                let ring = (dx / 7.0).powi(2) + (dy / 1.6).powi(2);
                let band = (0.7..1.0).contains(&ring) && !(inside && dy < 0.0);
                if inside && !band {
                    c.set(px, py, tint(if dx + dy > 1.5 { PLANET_SHADE } else { PLANET }));
                } else if band {
                    c.set(px, py, tint(RING));
                }
            }
        }
    }
    // Two rows of dunes, the far one slower; a small world without its sky
    // has only the near one, so the dino stands out.
    let rows = [(true, 0.15, FAR, FAR_RIM), (false, 0.35, NEAR, NEAR_RIM)];
    for &(far, pace, body, rim) in &rows[usize::from(!v.sky)..] {
        for px in 0..w {
            let height = dune((px as f32 + 0.5) / f + g.distance * pace, far);
            let top = (v.row(height) - 0.5).ceil() as i32;
            for py in top.max(0)..ground {
                c.set(px, py, tint(if py == top { rim } else { body }));
            }
        }
    }
    // The ground's glowing edge, and pebbles going by beneath it.
    c.rect(0, ground, w, 1, tint(HORIZON));
    let scroll = (g.distance * f) as i64;
    for py in ground + 1..h {
        for px in 0..w {
            if hash(px as i64 + scroll, py as i64).is_multiple_of(17) {
                c.set(px, py, tint(PEBBLE));
            }
        }
    }
    for o in &g.obstacles {
        let (ow, _) = o.kind.size();
        if o.x * f > w as f32 {
            continue;
        }
        let (x, lift) = (o.x, o.kind.lift());
        let crystal = |c: &mut Canvas, x0: f32, x1: f32, tip: f32, h: f32| {
            spike(c, v, (x + x0, x + x1), x + tip, h, tint(CRYSTAL), tint(CRYSTAL_CORE));
        };
        match o.kind {
            Kind::Shard => crystal(c, 0.0, ow, 2.0, 6.0),
            Kind::Spire => crystal(c, 0.0, ow, 2.5, 9.0),
            Kind::Cluster => {
                crystal(c, 3.0, 8.6, 5.8, 6.0);
                crystal(c, 0.0, 4.5, 2.2, 4.5);
                crystal(c, 7.5, 12.0, 9.8, 4.0);
            }
            Kind::LowDrone | Kind::HighDrone => {
                block(c, v, (x + 1.0, lift + 0.6), (x + 9.0, lift + 2.6), tint(DRONE));
                disc(c, v, (x + 1.2, lift + 1.6), 1.0, tint(DRONE));
                disc(c, v, (x + 8.8, lift + 1.6), 1.0, tint(DRONE));
                let eye = if (ms / 250).is_multiple_of(2) { EYE } else { mix(EYE, DRONE, 0.5) };
                block(c, v, (x + 0.8, lift + 1.2), (x + 2.4, lift + 2.0), tint(eye));
                block(c, v, (x + 4.7, lift + 2.6), (x + 5.3, lift + 3.3), tint(MAST));
                let blade = if (ms / 80).is_multiple_of(2) { 3.5 } else { 1.5 };
                block(c, v, (x + 5.0 - blade, lift + 3.3), (x + 5.0 + blade, lift + 4.0), tint(ROTOR));
            }
        }
    }
    dino(c, v, g, &tint);
}

fn dino(c: &mut Canvas, v: View, g: &DinoDash, tint: &impl Fn(Color) -> Color) {
    let (x, y) = (DINO_X, g.y);
    // Dust kicked up behind, while it runs along the ground.
    if g.started && !g.over && y == 0.0 {
        for k in 0..3 {
            let age = (g.distance * 0.15 + k as f32 / 3.0).fract();
            let at = (x - 1.0 - age * 6.0, 0.3 + age * 1.6);
            block(c, v, at, (at.0 + 0.8, at.1 + 0.8), tint(mix(DUST, NEAR, age)));
        }
    }
    let feet = if y > 0.0 || !g.started || (g.distance as u32 / 4).is_multiple_of(2) {
        "...ss.bs.."
    } else {
        "....bs.ss."
    };
    let running = [".....bbbb.", "....bbebbb", "s...bbbbbb", "sb.bbaaa..",
        ".sbbbaas..", "..sbbbs...", feet];
    let (art, height): (&[&str], f32) = if g.ducking() {
        (&["......bbbb", "s...bbbbeb", "sbbbbbbaaa", "..bb.s..s."], DUCK)
    } else {
        (&running, STAND)
    };
    let pixel_h = height / art.len() as f32;
    for (row, line) in art.iter().enumerate() {
        let bottom = y + height - (row + 1) as f32 * pixel_h;
        for (col, pixel) in line.bytes().enumerate() {
            let color = match pixel {
                b'b' if g.over => CORAL,
                b'b' => BODY,
                b's' => SCALES,
                b'a' => BELLY,
                b'e' => PUPIL,
                _ => continue,
            };
            let left = x + col as f32;
            // Very small library cards can fit only a few pixels of the sprite.
            // Sample pixel centres so adjacent rows do not overwrite the eye.
            for py in (v.row(bottom + pixel_h) - 0.5).ceil() as i32
                ..(v.row(bottom) - 0.5).ceil() as i32
            {
                for px in (left * v.f - 0.5).ceil() as i32
                    ..((left + 1.0) * v.f - 0.5).ceil() as i32
                {
                    c.set(px, py, tint(color));
                }
            }
        }
    }
    // Sparks fly from the crash.
    if g.over && g.since_crash < 0.5 {
        let spread = 1.0 + g.since_crash * 14.0;
        for i in 0..7 {
            let a = i as f32 * 0.9 - 1.2;
            let at = (x + DINO_W + spread * a.cos(), y + 3.5 + spread * a.sin());
            c.set((at.0 * v.f).floor() as i32, v.row(at.1).floor() as i32, tint(if i % 2 == 0 { GOLD } else { BODY }));
        }
    }
}

/// The world as large as fits, 1 to 3 pixels a unit, at least `VIEW` units
/// wide. Spare rows go mostly to the sky.
pub fn render(frame: &mut Frame, area: Rect, g: &DinoDash, ms: u64) {
    let fits = |f: f32| f32::from(area.width) >= VIEW * f && f32::from(area.height) * 2.0 >= (ABOVE + BELOW) * f;
    let Some(f) = [3.0, 2.0, 1.0].into_iter().find(|&f| fits(f)) else {
        return super::too_small(frame, area, (VIEW as u16, ((ABOVE + BELOW) as u16).div_ceil(2)));
    };
    let mut canvas = Canvas::new(area);
    let spare = canvas.h - ((ABOVE + BELOW) * f) as i32;
    let ground = spare * 2 / 3 + (ABOVE * f) as i32;
    draw(&mut canvas, View { f, ground, sky: true }, g, ms, |c| c);
    let buf = frame.buffer_mut();
    canvas.draw(buf, area);
    let state = if g.over && g.best == g.score() && g.best > 0 {
        Some(caption("NEW BEST", "space run again", GOLD))
    } else if g.over {
        Some(caption("CRASHED", "space run again", CORAL))
    } else if g.paused {
        Some(caption("PAUSED", "p resume", GOLD))
    } else if !g.started {
        Some(caption("READY", "↑ or space to run", ACCENT))
    } else {
        None
    };
    if let Some(line) = state {
        let lw = line.width() as u16;
        let row = (ground / 2) as u16 / 3;
        let sky = mix(SKY_TOP, SKY_LOW, f32::from(row * 2) / ground as f32);
        if lw <= area.width {
            buf.set_line(area.x + (area.width - lw) / 2, area.y + row, &line.bg(sky), lw);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::dino_dash::Obstacle;
    use ratatui::{Terminal, backend::TestBackend, buffer::Buffer};

    fn screen(g: &DinoDash, w: u16, h: u16) -> Buffer {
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
    fn the_world_fits_inside_an_80_by_24_terminal() {
        let g = DinoDash::seeded(1);
        assert!(!text(&screen(&g, 78, 22)).contains("too small"));
        assert!(text(&screen(&g, 75, 22)).contains("too small"), "narrower hides too much of the way ahead");
        assert!(text(&screen(&g, 78, 14)).contains("too small"));
    }

    #[test]
    fn captions_follow_the_run() {
        let mut g = DinoDash::seeded(1);
        assert!(text(&screen(&g, 78, 22)).contains("READY"));
        g.started = true;
        assert!(!text(&screen(&g, 78, 22)).contains("READY"));
        g.paused = true;
        assert!(text(&screen(&g, 78, 22)).contains("PAUSED"));
        g.paused = false;
        g.over = true;
        g.distance = 400.0;
        g.best = 500;
        assert!(text(&screen(&g, 78, 22)).contains("CRASHED"));
        g.best = g.score();
        assert!(text(&screen(&g, 78, 22)).contains("NEW BEST"));
    }

    #[test]
    fn obstacles_in_view_are_drawn() {
        let mut g = DinoDash::seeded(1);
        g.obstacles = vec![Obstacle { kind: Kind::Spire, x: 30.0 }];
        let buf = screen(&g, 78, 22);
        assert!(has(&buf, CRYSTAL) && !has(&buf, DRONE));
        g.obstacles = vec![Obstacle { kind: Kind::HighDrone, x: 30.0 }];
        assert!(has(&screen(&g, 78, 22), DRONE));
        g.obstacles = vec![Obstacle { kind: Kind::Shard, x: 90.0 }];
        assert!(!has(&screen(&g, 78, 22), CRYSTAL), "beyond the edge");
    }

    #[test]
    fn the_dino_crouches_when_ducking() {
        // The rows any of the dino's green body shows on.
        let rows = |g: &DinoDash| {
            let buf = screen(g, 78, 22);
            (0..22).filter(|&y| (0..20).any(|x| buf[(x, y)].fg == BODY || buf[(x, y)].bg == BODY)).count()
        };
        let mut g = DinoDash::seeded(1);
        g.started = true;
        let standing = rows(&g);
        g.handle_key(crossterm::event::KeyCode::Down);
        assert!(rows(&g) < standing);
    }
}
