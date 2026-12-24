//! The Maze Chase screen, drawn in half-block pixels. Each tile is a square
//! of pixels, as many as fit: the walls are neon outlines with rounded
//! corners round solid blocks, and the player and the ghosts are sprites as
//! wide as the corridors they run along. Under the maze a legend names how
//! each colour of ghost hunts.

use super::{
    pixels::Canvas,
    theme::{ACCENT, CORAL, FAINT, GOLD, MUTED, TEXT, WHITE, bold, caption, center, fg, mix, pulse, put},
};
use crate::games::maze_chase::{BONUS, CAUGHT, Dir, Hunt, LIVES, MazeChase, Mode, POWER, Pellet};
use ratatui::{
    Frame,
    buffer::Buffer,
    layout::Rect,
    style::{Color, Stylize},
    text::{Line, Span},
};

pub const KEYS: &[(&str, &str)] = &[
    ("←↑↓→/wasd", "steer"),
    ("space", "pause"),
    ("r", "new game"),
    ("esc", "library"),
    ("q", "quit"),
];

const BOARD: Color = Color::Rgb(18, 19, 28);
const WALL: Color = Color::Rgb(160, 215, 85);
const PELLET: Color = Color::Rgb(225, 215, 170);
/// Scared ghosts turn a washed-out grey, unlike any ghost's own colour.
const SCARED: Color = Color::Rgb(135, 142, 185);
const PUPIL: Color = Color::Rgb(30, 32, 70);
/// Each way of hunting has its own colour, in the order of `Hunt::ALL`.
const GHOSTS: [Color; 6] = [
    Color::Rgb(180, 125, 255),
    Color::Rgb(100, 175, 255),
    Color::Rgb(255, 160, 80),
    Color::Rgb(255, 125, 180),
    Color::Rgb(255, 90, 90),
    Color::Rgb(235, 225, 110),
];
/// Pixels a tile, largest first.
const SCALES: [u16; 5] = [7, 6, 5, 4, 3];
/// Seconds of power left when scared ghosts start to flash.
const WEARING_OFF: f32 = 2.0;

/// The round, lives as hearts, the score, and pellets left.
pub fn status(g: &MazeChase) -> Line<'static> {
    let lost = usize::from(LIVES - g.lives);
    Line::from(vec![
        Span::raw(" "),
        Span::styled("ROUND ", fg(MUTED)),
        Span::styled(g.round.to_string(), bold(TEXT)),
        Span::styled(" · ", fg(FAINT)),
        Span::styled("♥".repeat(usize::from(g.lives)), bold(CORAL)),
        Span::styled("♥".repeat(lost), fg(FAINT)),
        Span::styled(" · ", fg(FAINT)),
        Span::styled("SCORE ", fg(MUTED)),
        Span::styled(g.score.to_string(), bold(TEXT)),
        Span::styled(" · ", fg(FAINT)),
        Span::styled("PELLETS ", fg(MUTED)),
        Span::styled(g.left.to_string(), bold(TEXT)),
        Span::raw(" "),
    ])
}

/// Where the maze sits on screen: its top-left corner, the pixels a tile,
/// and the area text over it is clipped to.
#[derive(Clone, Copy)]
pub struct Grid {
    pub x: u16,
    pub y: u16,
    pub s: u16,
    pub clip: Rect,
}

/// The screen size of a maze `w`×`h` tiles drawn `s` pixels a tile.
pub fn grid_size(w: usize, h: usize, s: u16) -> (u16, u16) {
    (w as u16 * s, (h as u16 * s).div_ceil(2))
}

/// Draw the maze with its pellets, ghosts and player, on `board` if given,
/// every colour passed through `shade`. `ms` drives the animation.
pub fn draw(buf: &mut Buffer, grid: Grid, g: &MazeChase, ms: u64, board: Option<Color>, shade: impl Fn(Color) -> Color) {
    let s = i32::from(grid.s);
    let (cols, rows) = grid_size(g.width(), g.height(), grid.s);
    let area = Rect::new(grid.x, grid.y, cols, rows);
    let mut cv = Canvas::new(area);
    let (pw, ph) = (g.width() as i32 * s, g.height() as i32 * s);
    let bg = board.unwrap_or(BOARD);
    if let Some(c) = board {
        cv.rect(0, 0, pw, ph, shade(c));
    }
    let line = if g.cleared.is_some() { mix(WALL, WHITE, 0.7 * pulse(ms, 500)) } else { WALL };
    walls(&mut cv, g, s, line, bg, &shade);
    if let Some((x, y)) = g.door
        && s >= 3
    {
        cv.rect(x as i32 * s, y as i32 * s + s / 2, s, 1, shade(mix(line, WHITE, 0.5)));
    }
    let power = shade(mix(GOLD, WHITE, 0.5 * pulse(ms, 600)));
    for (y, row) in g.pellets.iter().enumerate() {
        for (x, pellet) in row.iter().enumerate() {
            let (ox, oy) = (x as i32 * s, y as i32 * s);
            match pellet {
                Some(Pellet::Small) if s < 6 => cv.set(ox + s / 2, oy + s / 2, shade(PELLET)),
                Some(Pellet::Small) => round(&mut cv, (ox, oy), s, 1.0, shade(PELLET)),
                Some(Pellet::Power) => round(&mut cv, (ox, oy), s, s as f32 * 0.45, power),
                None => {}
            }
        }
    }
    // A sprite's top-left pixel, and again a maze's width away while it goes
    // through a tunnel, so it leaves one side as it comes in the other.
    let spots = |(x, y): (f32, f32)| {
        let (ox, oy) = ((x * s as f32).round() as i32, (y * s as f32).round() as i32);
        let other = if ox < 0 { ox + pw } else { ox - pw };
        [(ox, oy), (other, oy)]
    };
    // More ghosts waiting at home than the house has room for stand in a
    // row across it, overlapping, in the order they stand.
    let mut waiting: Vec<usize> = (0..g.ghosts.len()).filter(|&i| matches!(g.ghosts[i].mode, Mode::Home(_))).collect();
    waiting.sort_by_key(|&i| (g.ghosts[i].mover.at.0, i));
    let crowded = !g.house.is_empty() && waiting.len() > g.house.len();
    let at = |i: usize| match waiting.iter().position(|&j| j == i) {
        Some(k) if crowded => {
            let (left, right) = (g.house[0], g.house[g.house.len() - 1]);
            let t = k as f32 / (waiting.len() - 1) as f32;
            (left.0 as f32 + t * (right.0 - left.0) as f32, left.1 as f32)
        }
        _ => g.ghosts[i].mover.pos(),
    };
    let flash = g.power < WEARING_OFF && (ms / 200).is_multiple_of(2);
    let skirt = ((ms / 180) % 2) as i32;
    for (i, ghost) in g.ghosts.iter().enumerate() {
        let color = GHOSTS[ghost.hunt as usize];
        let look = ghost.mover.dir;
        for o in spots(at(i)) {
            match ghost.mode {
                Mode::Eyes => eye(&mut cv, o, s, look, shade(WHITE)),
                _ if ghost.scared => {
                    let (body, face) = if flash { (WHITE, SCARED) } else { (SCARED, PUPIL) };
                    ghost_body(&mut cv, o, s, skirt, shade(body));
                    worried(&mut cv, o, s, shade(face));
                }
                Mode::Home(_) => {
                    ghost_body(&mut cv, o, s, skirt, shade(mix(color, bg, 0.45)));
                    eye(&mut cv, o, s, look, shade(mix(WHITE, bg, 0.35)));
                }
                Mode::Hunting => {
                    ghost_body(&mut cv, o, s, skirt, shade(color));
                    eye(&mut cv, o, s, look, shade(WHITE));
                }
            }
        }
    }
    if !g.over {
        let color = if g.ready() { mix(ACCENT, WHITE, 0.4 * pulse(ms, 900)) } else { ACCENT };
        let t = g.caught.map_or(0.0, |t| t / CAUGHT);
        for o in spots(g.player.pos()) {
            player(&mut cv, o, s, g.player.dir, t, shade(color), shade(bg));
        }
    }
    cv.draw(buf, area);
    // A caught ghost's points rise from where it was caught.
    if let Some(b) = g.bonus {
        let (ox, oy) = spots(b.at)[0];
        let text = format!("+{}", b.points);
        let lift = u16::from(b.age > BONUS / 2.0);
        let x = (i32::from(grid.x) + ox + s / 2 - text.len() as i32 / 2).max(0) as u16;
        let y = (grid.y + ((oy + s / 2) / 2).max(0) as u16).saturating_sub(lift);
        put(buf, grid.clip, x, y, &text, bold(shade(GOLD)));
    }
}

/// The walls: a bright line round the edge of every block, its outer
/// corners rounded off, with a glow just inside it and the rest of the
/// block filled in dark. The maze's own edge gets a line too, so the frame
/// round it comes out doubled.
fn walls(cv: &mut Canvas, g: &MazeChase, s: i32, line: Color, bg: Color, shade: &impl Fn(Color) -> Color) {
    let (pw, ph) = (g.width() as i32 * s, g.height() as i32 * s);
    let wall = |x: i32, y: i32| (0..pw).contains(&x) && (0..ph).contains(&y) && g.walls[(y / s) as usize][(x / s) as usize];
    let edge = |x: i32, y: i32| wall(x, y) && !(wall(x - 1, y) && wall(x + 1, y) && wall(x, y - 1) && wall(x, y + 1));
    let (glow, body, line) = (shade(mix(line, bg, 0.6)), shade(mix(line, bg, 0.85)), shade(line));
    for y in 0..ph {
        for x in 0..pw {
            if !wall(x, y) {
                continue;
            }
            let across = !wall(x - 1, y) || !wall(x + 1, y);
            let down = !wall(x, y - 1) || !wall(x, y + 1);
            if s >= 3 && across && down {
                continue;
            }
            let c = if edge(x, y) {
                line
            } else if (-1..=1).any(|dy| (-1..=1).any(|dx| edge(x + dx, y + dy))) {
                glow
            } else {
                body
            };
            cv.set(x, y, c);
        }
    }
}

/// Fill the pixels of the tile at `(ox, oy)` within `r` of its middle.
fn round(cv: &mut Canvas, (ox, oy): (i32, i32), s: i32, r: f32, c: Color) {
    let mid = (s - 1) as f32 / 2.0;
    for j in 0..s {
        for i in 0..s {
            if (i as f32 - mid).powi(2) + (j as f32 - mid).powi(2) <= r * r {
                cv.set(ox + i, oy + j, c);
            }
        }
    }
}

/// The player: a round body with two eyes looking the way it is heading.
/// Once caught (`t` running 0 to 1), it shrinks away in a burst of sparks.
fn player(cv: &mut Canvas, o: (i32, i32), s: i32, look: Dir, t: f32, color: Color, eyes: Color) {
    let mid = (s - 1) as f32 / 2.0;
    let shrink = (t / 0.7).min(1.0);
    if shrink < 1.0 {
        round(cv, o, s, (mid + 0.3) * (1.0 - shrink), color);
    }
    if t == 0.0 && s >= 5 {
        let (lx, ly) = look.step();
        let apart = (s / 4) as f32 + if s % 2 == 0 { 0.5 } else { 0.0 };
        let shift = if s >= 7 { (lx as f32, ly as f32) } else { (0.0, 0.0) };
        let y = (mid - s as f32 / 5.0 + shift.1).round() as i32;
        for side in [-1.0, 1.0] {
            let x = (mid + side * apart + shift.0).round() as i32;
            cv.set(o.0 + x, o.1 + y, eyes);
        }
    }
    if t > 0.4 {
        let f = (t - 0.4) / 0.6;
        let d = 1.0 + f * s as f32;
        let spark = mix(color, eyes, f);
        let (cx, cy) = (o.0 as f32 + mid, o.1 as f32 + mid);
        for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (0.7, 0.7), (-0.7, 0.7), (0.7, -0.7), (-0.7, -0.7)] {
            cv.set((cx + dx * d).round() as i32, (cy + dy * d).round() as i32, spark);
        }
    }
}

/// A ghost: a domed body over a wavy hem, which ripples as `skirt` flips.
fn ghost_body(cv: &mut Canvas, (ox, oy): (i32, i32), s: i32, skirt: i32, c: Color) {
    let mid = (s - 1) as f32 / 2.0;
    for j in 0..s {
        for i in 0..s {
            let dome = j < s / 2 && (i as f32 - mid).powi(2) + (j as f32 - mid).powi(2) > (mid + 0.3).powi(2);
            let hem = s >= 3 && j == s - 1 && if s == 3 { i == 1 } else { (i + skirt) % 2 == 1 };
            if !dome && !hem {
                cv.set(ox + i, oy + j, c);
            }
        }
    }
}

/// The box a ghost's one big eye fills, a pixel below its top: the eye's
/// left column, width and height.
fn eye_box(s: i32) -> (i32, i32, i32) {
    let margin = (s + 1) / 4;
    (margin, s - 2 * margin, ((s - 1) / 2).max(1))
}

/// A ghost's one big eye, its pupil looking the way it is heading. The
/// smallest ghosts have only the white of it.
fn eye(cv: &mut Canvas, (ox, oy): (i32, i32), s: i32, look: Dir, white: Color) {
    if s < 3 {
        return;
    }
    let (left, w, h) = eye_box(s);
    cv.rect(ox + left, oy + 1, w, h, white);
    if s >= 4 {
        let (lx, ly) = look.step();
        let pw = if w % 2 == 1 { 1 } else { w / 2 };
        let along = |room: i32, d: isize| ((room as f32 / 2.0) * (1 + d) as f32).round() as i32;
        cv.rect(ox + left + along(w - pw, lx), oy + 1 + along(h - 1, ly), pw, 1, PUPIL);
    }
}

/// A scared ghost's face: its eye shut tight over a wobbly mouth.
fn worried(cv: &mut Canvas, (ox, oy): (i32, i32), s: i32, c: Color) {
    if s < 3 {
        return;
    }
    let (left, w, h) = eye_box(s);
    if s < 5 {
        return cv.rect(ox + left, oy + 1, w, h, c);
    }
    cv.rect(ox + left, oy + h, w, 1, c);
    for i in (1..s - 1).filter(|i| i % 2 == 1) {
        cv.set(ox + i, oy + s - 2, c);
    }
}

/// One coloured dot and name for each way the ghosts in play hunt, as many
/// as fit across `area`.
fn legend(buf: &mut Buffer, area: Rect, g: &MazeChase) {
    let mut hunts: Vec<Hunt> = Vec::new();
    for ghost in &g.ghosts {
        if !hunts.contains(&ghost.hunt) {
            hunts.push(ghost.hunt);
        }
    }
    let line = |hunts: &[Hunt]| {
        let mut spans = Vec::new();
        for (i, &hunt) in hunts.iter().enumerate() {
            if i > 0 {
                spans.push(Span::raw("   "));
            }
            spans.push(Span::styled("● ", fg(GHOSTS[hunt as usize])));
            spans.push(Span::styled(hunt.name(), fg(MUTED)));
        }
        Line::from(spans)
    };
    while line(&hunts).width() > usize::from(area.width) {
        hunts.pop();
    }
    let line = line(&hunts);
    let lw = line.width() as u16;
    buf.set_line(area.x + (area.width - lw) / 2, area.y, &line, lw);
}

/// The maze centred at the largest scale that fits, with the power left set
/// into its top wall, its state into the bottom one, and the legend below.
pub fn render(frame: &mut Frame, area: Rect, g: &MazeChase, ms: u64) {
    let (w, h) = (g.width(), g.height());
    let size = |s| {
        let (bw, bh) = grid_size(w, h, s);
        (bw, bh + 1)
    };
    let Some(s) = SCALES.into_iter().find(|&s| size(s).0 <= area.width && size(s).1 <= area.height) else {
        return super::too_small(frame, area, size(SCALES[SCALES.len() - 1]));
    };
    let (bw, bh) = grid_size(w, h, s);
    let Some(board) = center(area, bw, bh + 1).map(|r| Rect { height: bh, ..r }) else {
        return;
    };
    let buf = frame.buffer_mut();
    draw(buf, Grid { x: board.x, y: board.y, s, clip: board }, g, ms, Some(BOARD), |c| c);
    legend(buf, Rect { y: board.bottom(), height: 1, ..area }, g);
    let mut lines = Vec::new();
    if g.power > 0.0 && g.caught.is_none() && !g.over && g.cleared.is_none() {
        let left = (g.power.ceil() as usize).min(POWER as usize);
        let bar = if g.power < WEARING_OFF && (ms / 200).is_multiple_of(2) { WHITE } else { GOLD };
        let meter = Line::from(vec![
            Span::styled(" POWER ", bold(TEXT)),
            Span::styled("■".repeat(left), bold(bar)),
            Span::styled("□".repeat(POWER as usize - left), fg(FAINT)),
            Span::raw(" "),
        ]);
        lines.push((board.y, meter));
    }
    let round = format!("ROUND {}", g.round);
    let state = if g.over {
        Some(caption("GAME OVER", "r new game", CORAL))
    } else if g.cleared.is_some() {
        Some(caption(&format!("{round} CLEARED"), "a new maze is coming", ACCENT))
    } else if g.paused {
        Some(caption("PAUSED", "space resume", GOLD))
    } else if g.caught.is_some() {
        Some(caption("CAUGHT", if g.lives == 0 { "no lives left" } else { "get ready" }, CORAL))
    } else if g.ready() {
        Some(caption(if g.round == 1 { "READY" } else { &round }, "steer to start", ACCENT))
    } else {
        None
    };
    lines.extend(state.map(|line| (board.bottom() - 1, line)));
    for (y, line) in lines {
        let lw = line.width() as u16;
        if lw <= bw {
            buf.set_line(board.x + (bw - lw) / 2, y, &line.bg(BOARD), lw);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::maze_chase::{HEIGHT, Settings, WIDTH};
    use ratatui::{Terminal, backend::TestBackend};

    fn game(ghosts: usize) -> MazeChase {
        MazeChase::seeded(WIDTH, HEIGHT, Settings { ghosts, ..Settings::default() }, 1)
    }

    fn screen(g: &MazeChase, w: u16, h: u16) -> Buffer {
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| render(f, f.area(), g, 0)).unwrap();
        t.backend().buffer().clone()
    }

    fn row(buf: &Buffer, y: u16) -> String {
        (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect()
    }

    /// The columns any part of which is drawn in `c`.
    fn columns_in(buf: &Buffer, c: Color) -> Vec<u16> {
        let a = buf.area;
        (0..a.width).filter(|&x| (0..a.height).any(|y| buf[(x, y)].fg == c || buf[(x, y)].bg == c)).collect()
    }

    #[test]
    fn the_maze_fits_inside_an_80_by_24_terminal() {
        // 80×24 less the frame round every game, with a row for the legend.
        let (w, h) = grid_size(WIDTH, HEIGHT, 3);
        assert!(w <= 78 && h < 22, "{w}×{h}");
        let buf = screen(&game(4), 78, 22);
        let x = (78 - w) / 2 + 2;
        assert_eq!((buf[(x, 0)].symbol(), buf[(x, 0)].fg), ("▀", WALL), "the frame runs along the top");
        assert!(row(&buf, h - 1).contains("READY"), "the state sits in the bottom wall");
    }

    #[test]
    fn sprites_are_as_wide_as_the_corridors() {
        let mut g = game(1);
        // Paused, so the caption is not in the player's colour.
        g.paused = true;
        for ((w, h), s) in [((78, 22), 3), ((84, 29), 4), ((147, 50), 7)] {
            let cols = columns_in(&screen(&g, w, h), ACCENT);
            assert_eq!(cols.len() as u16, s, "the player spans the corridor at {w}×{h}: {cols:?}");
            assert_eq!(cols.last().unwrap() - cols[0], s - 1, "in one piece");
        }
    }

    #[test]
    fn the_power_left_shows_in_the_top_wall() {
        let mut g = game(4);
        g.power = 4.5;
        let buf = screen(&g, 78, 22);
        assert!(row(&buf, 0).contains("POWER ■■■■■□□"), "{}", row(&buf, 0));
    }

    #[test]
    fn the_legend_names_how_each_ghost_hunts() {
        let buf = screen(&game(4), 78, 22);
        let legend = row(&buf, 21);
        for name in ["Chaser", "Ambusher", "Flanker", "Wanderer"] {
            assert!(legend.contains(name), "{legend}");
        }
        assert!(!legend.contains("Greedy"), "only the ghosts in play");
        let narrow = row(&screen(&game(8), 64, 22), 21);
        assert!(narrow.contains("Chaser") && !narrow.contains("Predictor"), "as many as fit: {narrow}");
    }
}
