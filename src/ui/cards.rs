//! Attract-mode scenes for the library cards: each is a short looping demo of
//! its game, drawn as a pure function of time `t` (ms). `b` sets brightness:
//! idle cards sit dim, the selected card eases up to full colour.
use std::collections::VecDeque;

use super::{
    arrows::{Grid as ArrowGrid, SLIDE_MS, color as arrow_color, draw_arrow, leaving},
    chess::{DARK, LIGHT, glyph, piece_color},
    chicken_hope::{BEAK, CAR_COLORS, COMB, FEATHERS, GRASS, ROAD},
    dino_dash::{ABOVE, BELOW, View as DuneView, draw as draw_dunes},
    game_2048::{SLOT, tile_colors},
    maze_chase::{Grid as MazeGrid, draw as draw_maze, grid_size as maze_size},
    minesweeper::{COVER, NUMBER_COLORS},
    pixels::Canvas,
    theme::{ACCENT, CORAL, DIM, FAINT, INK, MUTED, TEXT, WHITE, bold, center, ease_out, fg, fill, mix, pulse, put},
    sand_tetris::grain_color,
    shikaku::{Grid as ShikakuGrid, colors as shikaku_colors, tile as shikaku_tile},
    star_swarm::{DRONES, SPRITES as DRONE_ART},
    tic_tac_toe::draw_mark,
    word_lock::color as mark_color,
};
use crate::games::{
    arrows::Arrows,
    chess::{Kind, Player},
    dino_dash::DinoDash,
    maze_chase::{Dir as MazeDir, MazeChase, Settings as MazeSettings},
    sand_tetris::{GRAIN, Grain, SAND_STEP, SandTetris},
    shikaku::Region,
    word_lock::{Mark, marks},
};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
};

/// The frame each card holds while idle. A selected card plays on from here,
/// so selecting a card never jump-cuts.
pub const POSTER: [u64; 16] = [0, 3220, 500, 480, 0, 0, 0, 0, 0, 2200, 2000, 2350, 1450, 1500, 800, 0];

pub fn draw(game: usize, buf: &mut Buffer, area: Rect, t: u64, b: f32) {
    if area.width < 8 || area.height < 3 {
        return;
    }
    match game {
        0 => snake(buf, area, t, b),
        1 => tic_tac_toe(buf, area, t, b),
        2 => pong(buf, area, t, b),
        3 => tetris(buf, area, t, b),
        4 => game_2048(buf, area, t, b),
        5 => minesweeper(buf, area, t, b),
        6 => chess(buf, area, t, b),
        7 => sand_tetris(buf, area, t, b),
        8 => arrows(buf, area, t, b),
        9 => shikaku(buf, area, t, b),
        10 => maze_chase(buf, area, t, b),
        11 => dino_dash(buf, area, t, b),
        12 => word_lock(buf, area, t, b),
        13 => sudoku(buf, area, t, b),
        14 => star_swarm(buf, area, t, b),
        _ => chicken_hope(buf, area, t, b),
    }
}

fn tint(c: Color, b: f32) -> Color {
    mix(DIM, c, b)
}

/// A snake weaves down the card along every other pixel row, eating apples and
/// growing as it goes.
fn snake(buf: &mut Buffer, area: Rect, t: u64, b: f32) {
    const HEAD: Color = Color::Rgb(190, 255, 150);
    const TAIL: Color = Color::Rgb(40, 140, 80);
    const APPLE: Color = Color::Rgb(255, 90, 90);
    let mut cv = Canvas::new(area);
    let rows: Vec<i32> = (1..cv.h - 1).step_by(2).collect();
    let mut path = Vec::new();
    for (i, &y) in rows.iter().enumerate() {
        let mut xs: Vec<i32> = (1..cv.w - 1).collect();
        if i % 2 == 1 {
            xs.reverse();
        }
        let end = xs[xs.len() - 1];
        path.extend(xs.into_iter().map(|x| (x, y)));
        if i + 1 < rows.len() {
            path.push((end, y + 1));
        }
    }
    let len = path.len() as u64;
    if len < 12 {
        return;
    }
    // Start two fifths along the track so the idle frame shows a turn.
    let head = 6 + (len * 2 / 5 + t / 70) % (len - 6);
    let apples: Vec<u64> = (1..=4).map(|j| 6 + j * (len - 6) / 5).collect();
    let eaten = apples.iter().filter(|&&a| a <= head).count() as u64;
    let body = 4 + len / 14 + 3 * eaten;
    if let Some(&a) = apples.iter().find(|&&a| a > head) {
        let (x, y) = path[a as usize];
        cv.set(x, y, tint(mix(APPLE, WHITE, 0.35 * pulse(t, 560)), b));
    }
    for s in 0..body.min(head + 1) {
        let (x, y) = path[(head - s) as usize];
        cv.set(x, y, tint(mix(HEAD, TAIL, s as f32 / body as f32), b));
    }
    cv.draw(buf, area);
}

/// X and O trade moves until X completes the left column, which blinks.
fn tic_tac_toe(buf: &mut Buffer, area: Rect, t: u64, b: f32) {
    const MOVES: [usize; 7] = [4, 1, 0, 8, 6, 2, 3];
    const WIN: [usize; 3] = [0, 3, 6];
    const STEP: u64 = 520;
    const HOVER: u64 = 260;
    let ch = (area.height.saturating_sub(2) / 3).clamp(1, 3);
    let cw = (2 * ch + 1).min(area.width.saturating_sub(2) / 3);
    let Some(g) = center(area, 3 * cw + 2, 3 * ch + 2).filter(|_| cw >= 3) else {
        return;
    };
    let line = fg(tint(MUTED, b));
    let (v1, v2) = (g.x + cw, g.x + 2 * cw + 1);
    for y in g.top()..g.bottom() {
        put(buf, area, v1, y, "│", line);
        put(buf, area, v2, y, "│", line);
    }
    for y in [g.y + ch, g.y + 2 * ch + 1] {
        for x in g.left()..g.right() {
            put(buf, area, x, y, if x == v1 || x == v2 { "┼" } else { "─" }, line);
        }
    }
    let t = t % (7 * STEP + 1600);
    let placed = (0..7).filter(|&k| t >= k * STEP + HOVER).count();
    let cell = |i: usize| Rect::new(g.x + (i % 3) as u16 * (cw + 1), g.y + (i / 3) as u16 * (ch + 1), cw, ch);
    if placed < 7 && t >= placed as u64 * STEP {
        fill(buf, cell(MOVES[placed]), tint(Color::Rgb(44, 48, 64), b));
    }
    let blink = placed == 7 && ((t - (6 * STEP + HOVER)) / 160).is_multiple_of(2);
    for (k, &i) in MOVES.iter().enumerate().take(placed) {
        let mark = if k % 2 == 0 { 'X' } else { 'O' };
        let base = if mark == 'X' { ACCENT } else { CORAL };
        let since = t - (k as u64 * STEP + HOVER);
        // Marks land bright and settle into their colour.
        let c = if blink && WIN.contains(&i) { WHITE } else { mix(WHITE, base, since as f32 / 160.0) };
        draw_mark(buf, cell(i), mark, tint(c, b));
    }
}

/// A rally: the ball (with a short motion trail) bounces between paddles that
/// track it more closely the nearer it gets.
fn pong(buf: &mut Buffer, area: Rect, t: u64, b: f32) {
    const BALL: Color = Color::Rgb(250, 215, 90);
    const PADDLE: Color = Color::Rgb(235, 238, 250);
    let mut cv = Canvas::new(area);
    let (w, h) = (cv.w as f64, cv.h as f64);
    for y in (0..cv.h).filter(|y| y % 4 < 2) {
        cv.set(cv.w / 2, y, tint(FAINT, b));
    }
    let (lo, hi) = (2.0, w - 3.0);
    let span = hi - lo;
    let (vx, vy) = (span / 1100.0, (h - 1.0) / 640.0);
    let ball = |t: f64| (tri(t * vx, lo, hi), tri(t * vy, 0.0, h - 1.0));
    let tf = t as f64;
    let (bx, _) = ball(tf);
    let (_, lag_y) = ball((tf - 50.0).max(0.0));
    let paddle_h = (cv.h / 4).max(3);
    let mid = h / 2.0;
    let near_left = 1.0 - (bx - lo) / span;
    for (x, near) in [(1, near_left), (cv.w - 2, 1.0 - near_left)] {
        let y = mid + (lag_y - mid) * (0.2 + 0.8 * near);
        let top = (y - paddle_h as f64 / 2.0).round().clamp(0.0, (cv.h - paddle_h) as f64);
        cv.rect(x, top as i32, 1, paddle_h, tint(PADDLE, b));
    }
    for (dt, a) in [(70.0, 0.25), (35.0, 0.5), (0.0, 1.0)] {
        let (x, y) = ball((tf - dt).max(0.0));
        cv.set(x.round() as i32, y.round() as i32, tint(mix(DIM, BALL, a), b));
    }
    cv.draw(buf, area);
}

/// Triangle wave: bounces `d` back and forth between `lo` and `hi`.
fn tri(d: f64, lo: f64, hi: f64) -> f64 {
    let span = hi - lo;
    if span <= 0.0 {
        return lo;
    }
    let m = d.rem_euclid(2.0 * span);
    lo + if m < span { m } else { 2.0 * span - m }
}

/// A T piece slides and rotates into a T-shaped gap; two lines flash and clear.
fn tetris(buf: &mut Buffer, area: Rect, t: u64, b: f32) {
    const PIECE: Color = Color::Rgb(190, 120, 255);
    const STACK: [Color; 6] = [
        Color::Rgb(90, 210, 230),
        Color::Rgb(240, 210, 90),
        Color::Rgb(120, 220, 110),
        Color::Rgb(240, 100, 110),
        Color::Rgb(90, 130, 240),
        Color::Rgb(245, 160, 80),
    ];
    const STEP: u64 = 120;
    let mut cv = Canvas::new(area);
    let well_h = cv.h - 1;
    if well_h < 7 || cv.w < 12 {
        return;
    }
    let x0 = (cv.w - 10) / 2;
    let wall = tint(MUTED, b);
    cv.rect(x0 - 1, 0, 1, cv.h, wall);
    cv.rect(x0 + 10, 0, 1, cv.h, wall);
    cv.rect(x0 - 1, well_h, 12, 1, wall);
    let land = (well_h - 2) as u64;
    let t_land = land * STEP;
    let t = t % (t_land + 1300);
    let bottom = well_h - 1;
    let full: [(i32, &[i32]); 2] = [(bottom, &[5]), (bottom - 1, &[4, 5, 6])];
    let loose: [(i32, &[i32]); 2] = [(bottom - 2, &[0, 1, 2, 8, 9]), (bottom - 3, &[0, 9])];
    let block = |x: i32, y: i32| tint(STACK[((x * 3 + y * 2) % 6) as usize], b);
    if t >= t_land + 700 {
        // Cleared: the loose blocks have dropped into the two empty rows.
        for (y, cols) in loose {
            for &x in cols {
                cv.set(x0 + x, y + 2, block(x, y));
            }
        }
        return cv.draw(buf, area);
    }
    let flash = t >= t_land && ((t - t_land) / 120).is_multiple_of(2);
    for (y, holes) in full {
        for x in (0..10).filter(|x| !holes.contains(x)) {
            cv.set(x0 + x, y, if flash { tint(WHITE, b) } else { block(x, y) });
        }
    }
    for (y, cols) in loose {
        for &x in cols {
            cv.set(x0 + x, y, block(x, y));
        }
    }
    let s = (t / STEP).min(land) as i32;
    let x = 1 + (s >= 1) as i32 + (s >= 3) as i32 + (s >= 5) as i32;
    let cells: [(i32, i32); 4] = match s {
        0..=1 => [(1, 0), (0, 1), (1, 1), (2, 1)],
        2..=3 => [(1, 0), (1, 1), (2, 1), (1, 2)],
        _ => [(0, 0), (1, 0), (2, 0), (1, 1)],
    };
    let color = tint(if flash { WHITE } else { PIECE }, b);
    for (cx, cy) in cells {
        cv.set(x0 + x + cx, s + cy, color);
    }
    cv.draw(buf, area);
}

/// Three left-moves cascade 2+2 → 4+4 → 8+8 into a 16, tiles sliding between
/// columns and new tiles fading in.
fn game_2048(buf: &mut Buffer, area: Rect, t: u64, b: f32) {
    const START: [[u32; 4]; 4] = [[2, 2, 4, 8], [0, 4, 0, 4], [2, 0, 2, 0], [0, 0, 0, 2]];
    const SPAWNS: [(usize, usize); 3] = [(3, 3), (1, 3), (2, 2)];
    const MOVE: u64 = 750;
    const SLIDE: u64 = 200;
    let tw = ((area.width + 1) / 4).saturating_sub(1).min(7);
    let th = if area.height >= 11 { 2 } else { 1 };
    // Rows always keep a one-row gap (touching rows read as bars); short cards
    // show only the top rows, where the cascade happens.
    let rows = ((area.height + 1) / (th + 1)).min(4) as usize;
    let Some(board) = center(area, 4 * tw + 3, rows as u16 * (th + 1) - 1).filter(|_| tw >= 3) else {
        return;
    };
    let gy = 1;
    let mut boards = vec![START];
    let mut moves = Vec::new();
    for &(sr, sc) in &SPAWNS {
        let prev = boards[boards.len() - 1];
        let (mut next, mut dest, mut merged) = ([[0; 4]; 4], [[0; 4]; 4], [[false; 4]; 4]);
        for r in 0..4 {
            (next[r], dest[r], merged[r]) = slide(prev[r]);
        }
        next[sr][sc] = 2;
        boards.push(next);
        moves.push((dest, merged));
    }
    let phase = t % (3 * MOVE + 1000);
    let m = (phase / MOVE).min(3) as usize;
    let local = phase - m as u64 * MOVE;
    let tile = |buf: &mut Buffer, r: usize, x: f32, v: u32, bg: Color, fgc: Color| {
        let rect = Rect::new(
            board.x + (x * (tw + 1) as f32).round() as u16,
            board.y + r as u16 * (th + gy),
            tw,
            th,
        );
        fill(buf, rect, tint(bg, b));
        let s = if v == 0 { String::new() } else { v.to_string() };
        if s.len() as u16 <= tw {
            let style = bold(tint(fgc, b)).bg(tint(bg, b));
            put(buf, rect, rect.x + (tw - s.len() as u16) / 2, rect.y + (th - 1) / 2, &s, style);
        }
    };
    for r in 0..rows {
        for c in 0..4 {
            tile(buf, r, c as f32, 0, SLOT, SLOT);
        }
    }
    if m < 3 && local < SLIDE {
        let e = ease_out(local as f32 / SLIDE as f32);
        for r in 0..rows {
            for c in 0..4 {
                let v = boards[m][r][c];
                if v > 0 {
                    let (bg, fgc) = tile_colors(v);
                    let x = c as f32 + (moves[m].0[r][c] as f32 - c as f32) * e;
                    tile(buf, r, x, v, bg, fgc);
                }
            }
        }
        return;
    }
    let shown = if m < 3 { m + 1 } else { 3 };
    for r in 0..rows {
        for c in 0..4 {
            let v = boards[shown][r][c];
            if v == 0 {
                continue;
            }
            let (mut bg, fgc) = tile_colors(v);
            if m < 3 && (r, c) == SPAWNS[m] {
                if local < 320 {
                    continue;
                }
                bg = mix(SLOT, bg, (local - 320) as f32 / 150.0);
            } else if m < 3 && moves[m].1[r][c] {
                // Merged tiles flash brighter for a moment.
                bg = mix(WHITE, bg, (local - SLIDE) as f32 / 160.0);
            }
            tile(buf, r, c as f32, v, bg, fgc);
        }
    }
}

/// Slide one 2048 row left. Returns the new row, where each source column went,
/// and which destination tiles were made by a merge.
fn slide(row: [u32; 4]) -> ([u32; 4], [usize; 4], [bool; 4]) {
    let (mut out, mut dest, mut merged) = ([0; 4], [0; 4], [false; 4]);
    let mut n = 0;
    for (c, &v) in row.iter().enumerate() {
        if v == 0 {
            continue;
        }
        if n > 0 && out[n - 1] == v && !merged[n - 1] {
            out[n - 1] *= 2;
            merged[n - 1] = true;
            dest[c] = n - 1;
        } else {
            out[n] = v;
            dest[c] = n;
            n += 1;
        }
    }
    (out, dest, merged)
}

/// The cursor walks to a square and clicks; the safe area opens in a ripple,
/// then the cursor walks to a mine on the edge and flags it. The loop starts
/// just after the ripple, so the idle frame shows an opened field and the
/// cursor moves off as soon as the card is selected.
fn minesweeper(buf: &mut Buffer, area: Rect, t: u64, b: f32) {
    const STEP: u64 = 110;
    const RIPPLE: u64 = 45;
    let cols = (area.width as i32 + 1).min(29) / 2;
    let rows = (area.height as i32).min(8);
    if cols < 6 || rows < 3 {
        return;
    }
    let gx = area.x + (area.width - (2 * cols as u16 - 1)) / 2;
    let gy = area.y + (area.height - rows as u16) / 2;
    let idx = |(r, c): (i32, i32)| (r * cols + c) as usize;
    let around = |(r, c): (i32, i32)| {
        (-1..=1)
            .flat_map(move |dr| (-1..=1).map(move |dc| (r + dr, c + dc)))
            .filter(move |&(rr, cc)| (rr, cc) != (r, c) && (0..rows).contains(&rr) && (0..cols).contains(&cc))
    };
    let click = (rows / 2, cols / 3);
    let mut mine = vec![false; (rows * cols) as usize];
    let mut seed = 0x2545_F491_u32 ^ (rows * 131 + cols) as u32;
    let (mut placed, mut tries) = (0, 0);
    while placed < (rows * cols / 6).max(3) && tries < 500 {
        tries += 1;
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let n = (seed >> 8) as i32 % (rows * cols);
        let p = (n / cols, n % cols);
        if mine[idx(p)] || ((p.0 - click.0).abs() <= 1 && (p.1 - click.1).abs() <= 1) {
            continue;
        }
        mine[idx(p)] = true;
        placed += 1;
    }
    let cells = || (0..rows).flat_map(move |r| (0..cols).map(move |c| (r, c)));
    let adj: Vec<usize> = cells().map(|p| around(p).filter(|&q| mine[idx(q)]).count()).collect();
    // Flood fill from the click, remembering how many steps out each cell is.
    let mut dist = vec![u64::MAX; mine.len()];
    dist[idx(click)] = 0;
    let mut queue = VecDeque::from([click]);
    while let Some(p) = queue.pop_front() {
        if adj[idx(p)] != 0 {
            continue;
        }
        for q in around(p) {
            if dist[idx(q)] == u64::MAX && !mine[idx(q)] {
                dist[idx(q)] = dist[idx(p)] + 1;
                queue.push_back(q);
            }
        }
    }
    let max_d = dist.iter().filter(|&&d| d != u64::MAX).max().copied().unwrap_or(0);
    let walk = |from: (i32, i32), to: (i32, i32)| {
        let mut path = vec![from];
        let mut p = from;
        while p != to {
            if p.1 != to.1 {
                p.1 += (to.1 - p.1).signum();
            } else {
                p.0 += (to.0 - p.0).signum();
            }
            path.push(p);
        }
        path
    };
    let to_click = walk((0, 0), click);
    let t_click = (to_click.len() as u64 - 1) * STEP + 150;
    let t_open = t_click + (max_d + 1) * RIPPLE + 300;
    let flag = cells().find(|&p| mine[idx(p)] && around(p).any(|q| dist[idx(q)] != u64::MAX));
    let to_flag = flag.map(|f| walk(click, f)).unwrap_or_else(|| vec![click]);
    let t_flag = t_open + (to_flag.len() as u64 - 1) * STEP + 150;
    let t = (t + t_open) % (t_flag + 1400);
    let at = |path: &[(i32, i32)], since: u64| path[((since / STEP) as usize).min(path.len() - 1)];
    let cursor = if t < t_click {
        at(&to_click, t)
    } else if t < t_open {
        click
    } else {
        at(&to_flag, t - t_open)
    };
    for p in cells() {
        let n = idx(p);
        let opened = t >= t_click && dist[n] <= (t - t_click) / RIPPLE;
        let (s, color) = if flag == Some(p) && t >= t_flag {
            ("⚑".to_string(), CORAL)
        } else if !opened {
            ("■".to_string(), COVER)
        } else if adj[n] == 0 {
            ("·".to_string(), FAINT)
        } else {
            (adj[n].to_string(), NUMBER_COLORS[adj[n] - 1])
        };
        let style = if p == cursor {
            Style::new().fg(INK).bg(tint(ACCENT, b))
        } else {
            fg(tint(color, b))
        };
        put(buf, area, gx + 2 * p.1 as u16, gy + p.0 as u16, &s, style);
    }
}

/// A game's last moves: a knight steps out, Black develops, and a rook slides
/// up the open file to mate on the back rank, where the king blinks. Squares
/// are two columns wide; short cards show the top ranks, where it happens.
fn chess(buf: &mut Buffer, area: Rect, t: u64, b: f32) {
    use Kind::*;
    use Player::*;
    const START: u64 = 150;
    const STEP: u64 = 750;
    const SLIDE: u64 = 260;
    // (file, rank), with a1 at (0, 0).
    const MOVES: [((i32, i32), (i32, i32)); 3] = [((2, 2), (3, 4)), ((1, 7), (2, 5)), ((4, 2), (4, 7))];
    let mut pieces: Vec<(Kind, Player, (i32, i32))> = vec![(King, White, (6, 0)), (Rook, White, (4, 2)), (Knight, White, (2, 2))];
    pieces.extend([0, 1, 2, 5, 6, 7].map(|f| (Pawn, White, (f, 1))));
    pieces.extend([(King, Black, (6, 7)), (Rook, Black, (0, 7)), (Knight, Black, (1, 7)), (Bishop, Black, (2, 7))]);
    pieces.extend([0, 1, 2, 5, 6, 7].map(|f| (Pawn, Black, (f, 6))));
    let rows = area.height.min(8);
    let Some(board) = center(area, 16, rows).filter(|_| rows >= 3) else {
        return;
    };
    for row in 0..rows {
        for file in 0..8u16 {
            let light = (7 - row + file) % 2 == 1;
            fill(buf, Rect::new(board.x + 2 * file, board.y + row, 2, 1), tint(if light { LIGHT } else { DARK }, b));
        }
    }
    let t = t % (START + 3 * STEP + 1400);
    let done = (0..3).filter(|&k| t >= START + k * STEP + SLIDE).count();
    for &(from, to) in &MOVES[..done] {
        if let Some(p) = pieces.iter_mut().find(|p| p.2 == from) {
            p.2 = to;
        }
    }
    let moving = (done < 3 && t >= START + done as u64 * STEP).then(|| MOVES[done]);
    let mate_at = START + 2 * STEP + SLIDE;
    // A piece's cell, if its rank is on the card.
    let cell = |f: f32, r: f32| {
        let row = (7.0 - r).round() as i32;
        (0..rows as i32).contains(&row).then(|| (board.x + (2.0 * f).round() as u16, board.y + row as u16))
    };
    for &(kind, owner, (f, r)) in &pieces {
        let Some((x, y)) = cell(f as f32, r as f32) else { continue };
        if moving.is_some_and(|(from, _)| from == (f, r)) {
            continue;
        }
        if kind == King && owner == Black && t >= mate_at && ((t - mate_at) / 220).is_multiple_of(2) {
            fill(buf, Rect::new(x, y, 2, 1), tint(CORAL, b));
        }
        put(buf, area, x, y, glyph(kind), bold(tint(piece_color(owner), b)));
    }
    if let Some((from, to)) = moving
        && let Some(&(kind, owner, _)) = pieces.iter().find(|p| p.2 == from)
    {
        let e = ease_out((t - START - done as u64 * STEP) as f32 / SLIDE as f32);
        let lerp = |a: i32, z: i32| a as f32 + (z - a) as f32 * e;
        if let Some((x, y)) = cell(lerp(from.0, to.0), lerp(from.1, to.1)) {
            put(buf, area, x, y, glyph(kind), bold(tint(piece_color(owner), b)));
        }
    }
}

/// A yellow piece drops into a gap in a yellow band of sand and crumbles into
/// it. The band, now joined wall to wall, flashes and clears.
fn sand_tetris(buf: &mut Buffer, area: Rect, t: u64, b: f32) {
    const LOOP: u64 = 2800;
    let mut cv = Canvas::new(area);
    let (w, h) = ((cv.w - 2) as usize, (cv.h - 1) as usize);
    if w < 14 || h < 9 {
        return;
    }
    let wall = tint(MUTED, b);
    cv.rect(0, 0, 1, cv.h, wall);
    cv.rect(cv.w - 1, 0, 1, cv.h, wall);
    cv.rect(0, cv.h - 1, cv.w, 1, wall);
    let mut g = SandTetris::seeded(w, h, 0x5EED);
    let speckle = |x: usize, y: usize| ((x * 7 + y * 3) % 4) as u8;
    // A floor in block-wide stripes of two colours, which never join up, and
    // a band with a V-shaped gap whose sides are steep enough to stay put.
    let gap = (w - 6) / 2;
    for (y, row) in g.sand.iter_mut().enumerate().skip(h - 2) {
        for (x, cell) in row.iter_mut().enumerate() {
            *cell = Some(Grain { color: 2 + (x / 3 % 2) as u8, shade: speckle(x, y) });
        }
    }
    for (depth, y) in (h - 5..h - 2).enumerate() {
        let open = gap + depth - 2..gap + 8 - depth;
        for x in (0..w).filter(|x| !open.contains(x)) {
            g.sand[y][x] = Some(Grain { color: 0, shade: speckle(x, y) });
        }
    }
    (g.piece, g.color, g.rotation, g.x, g.y) = (1, 0, 0, gap as i32 - GRAIN, 0);
    // After the piece lands, only the sand moves; no more pieces fall.
    let mut landed = false;
    for _ in 0..(t % LOOP) / 25 {
        if landed {
            g.step_sand();
            continue;
        }
        let y = g.y;
        g.update(SAND_STEP);
        landed = g.y < y;
    }
    let lit = (g.flash / 3) % 2 == 1;
    for (y, row) in g.sand.iter().enumerate() {
        for (x, grain) in row.iter().enumerate() {
            if let Some(grain) = grain {
                let c = if lit && g.clearing.contains(&(x, y)) { WHITE } else { grain_color(*grain) };
                cv.set(x as i32 + 1, y as i32, tint(c, b));
            }
        }
    }
    if !landed {
        for (x, y, grain) in g.piece_grains() {
            cv.set(x + 1, y, tint(grain_color(grain), b));
        }
    }
    cv.draw(buf, area);
}

/// Arrows leave a small board one at a time: each lights up, then slides
/// off along its own line. Once the board is empty it is dealt again.
fn arrows(buf: &mut Buffer, area: Rect, t: u64, b: f32) {
    const AIM: u64 = 200;
    const REST: u64 = 1000;
    let cols = (area.width / 2).min(14);
    let rows = area.height.min(7);
    if cols < 3 || rows < 2 {
        return;
    }
    let mut g = Arrows::seeded(rows.into(), cols.into(), 11);
    // Pick a different free arrow each time, noting when each one goes.
    let mut start = vec![0; g.arrows.len()];
    let mut clock = 0;
    for k in 0..g.arrows.len() {
        let free: Vec<usize> = (0..g.arrows.len()).filter(|&i| !g.arrows[i].out && g.blocker(i).is_none()).collect();
        let i = free[(k * 7 + 3) % free.len()];
        start[i] = clock;
        clock += AIM + (g.arrows[i].cells.len() + g.ray(i).len()) as u64 * SLIDE_MS;
        g.fire(g.arrows[i].head());
    }
    let t = t % (clock + REST);
    let grid = ArrowGrid {
        x: (area.x + (area.width - 2 * cols) / 2).into(),
        y: (area.y + (area.height - rows) / 2).into(),
        cw: 2,
        ch: 1,
        clip: area,
    };
    for r in 0..rows {
        for c in 0..cols {
            put(buf, area, grid.x as u16 + 2 * c + 1, grid.y as u16 + r, "·", fg(tint(FAINT, b)));
        }
    }
    for (i, a) in g.arrows.iter().enumerate() {
        let cells: Vec<(isize, isize)> = a.cells.iter().map(|&(r, c)| (r as isize, c as isize)).collect();
        if t < start[i] {
            draw_arrow(buf, grid, &cells, fg(tint(arrow_color(a), b)));
        } else if t < start[i] + AIM {
            draw_arrow(buf, grid, &cells, bold(tint(WHITE, b)));
        } else if let Some(cells) = leaving(&g, i, t - start[i] - AIM) {
            draw_arrow(buf, grid, &cells, bold(tint(WHITE, b)));
        }
    }
}

/// A small puzzle solved box by box: the cursor drags each rectangle out
/// from its corner, it drops into place in its colour, and once the grid is
/// full the boxes flash and it starts again.
fn shikaku(buf: &mut Buffer, area: Rect, t: u64, b: f32) {
    /// The boxes in the order they are drawn: two opposite corners, then
    /// the cell with the box's number.
    const BOXES: [[(usize, usize); 3]; 7] = [
        [(0, 0), (1, 1), (1, 0)],
        [(0, 2), (0, 4), (0, 3)],
        [(1, 2), (2, 4), (2, 3)],
        [(2, 0), (2, 1), (2, 1)],
        [(0, 5), (3, 5), (2, 5)],
        [(3, 0), (3, 2), (3, 0)],
        [(3, 3), (3, 4), (3, 4)],
    ];
    const STEP: u64 = 700;
    const DRAG: u64 = 420;
    const SOLVED: u64 = 1400;
    const REST: u64 = 600;
    let (rows, cols) = (4, 6);
    let Some((cw, ch)) = [(6, 3), (4, 2), (3, 1)].into_iter().find(|&(cw, ch)| {
        let gutter = u16::from(ch > 1);
        cols * cw - 1 <= area.width && rows * ch - gutter <= area.height
    }) else {
        return;
    };
    let gutter = u16::from(ch > 1);
    let grid = ShikakuGrid {
        x: area.x + (area.width - (cols * cw - 1)) / 2,
        y: area.y + (area.height - (rows * ch - gutter)) / 2,
        cw,
        ch,
    };
    let regions: Vec<Region> = BOXES.iter().map(|&[a, z, _]| Region::spanning(a, z)).collect();
    let colors = shikaku_colors(&regions);
    let t = t % (BOXES.len() as u64 * STEP + SOLVED + REST);
    let (k, since) = ((t / STEP) as usize, t % STEP);
    for r in 0..rows as usize {
        for c in 0..cols as usize {
            shikaku_tile(grid, buf, area, (r, c), |c| tint(c, b));
        }
    }
    let solved = t >= BOXES.len() as u64 * STEP && t < BOXES.len() as u64 * STEP + SOLVED;
    let flash = solved && ((t - BOXES.len() as u64 * STEP) / 175).is_multiple_of(2);
    let placed = if t >= BOXES.len() as u64 * STEP + SOLVED { 0 } else { k.min(BOXES.len()) };
    for (i, &region) in regions.iter().enumerate().take(placed) {
        let color = if flash { mix(colors[i], WHITE, 0.45) } else { colors[i] };
        fill(buf, grid.block(region).intersection(area), tint(color, b));
    }
    // The box being drawn grows from its corner, across and then down.
    let mut drawing = None;
    if k < BOXES.len() && since < DRAG {
        let [a, z, _] = BOXES[k];
        let (across, down) = (z.1 - a.1, z.0 - a.0);
        let steps = ((since * (across + down + 1) as u64) / DRAG) as usize;
        let cursor = (a.0 + steps.saturating_sub(across).min(down), a.1 + steps.min(across));
        let pending = Region::spanning(a, cursor);
        fill(buf, grid.block(pending).intersection(area), tint(Color::Rgb(46, 112, 96), b));
        fill(buf, grid.block(Region::spanning(cursor, cursor)).intersection(area), tint(ACCENT, b));
        drawing = Some(pending);
    } else if k < BOXES.len() {
        fill(buf, grid.block(regions[k]).intersection(area), tint(colors[k], b));
    }
    for (i, &[_, _, cell]) in BOXES.iter().enumerate() {
        let done = i < placed || (i == k && drawing.is_none() && k < BOXES.len());
        let color = if drawing.is_some_and(|p| p.contains(cell)) {
            WHITE
        } else if done {
            INK
        } else {
            TEXT
        };
        grid.number(buf, area, cell, regions[i].area(), tint(color, b));
    }
}

/// A maze that plays itself: the player makes for the nearest pellet while
/// two ghosts hunt it. A cleared maze, or a lost game, is followed by a new
/// maze.
fn maze_chase(buf: &mut Buffer, area: Rect, t: u64, b: f32) {
    const LOOP: u64 = 12_000;
    const FRAME: u64 = 40;
    const HOLD: u64 = 1500;
    // Two pixels a tile, and smaller than the game's own maze, as the scene
    // is played from the start each frame.
    let w = (usize::from(area.width) / 2).min(17);
    let h = usize::from(area.height).min(11);
    if w < 7 || h < 5 {
        return;
    }
    let deal = |seed| MazeChase::seeded(w, h, MazeSettings { ghosts: 2, ..MazeSettings::default() }, seed);
    let (mut seed, mut g, mut held, mut steered) = (7, deal(7), 0, None);
    for _ in 0..(t % LOOP) / FRAME {
        if g.cleared.is_some() || g.over {
            held += FRAME;
            if held >= HOLD {
                (seed, held, steered) = (seed + 1, 0, None);
                g = deal(seed);
            }
            continue;
        }
        // Choose a way only on reaching a new tile, or when standing.
        if steered != Some(g.player.at) || g.player.from == g.player.at {
            steered = Some(g.player.at);
            if let Some(dir) = toward_a_pellet(&g) {
                g.steer(dir);
            }
        }
        g.update(FRAME as f32 / 1000.0);
    }
    let (mw, mh) = maze_size(g.width(), g.height(), 2);
    let grid = MazeGrid { x: area.x + (area.width - mw) / 2, y: area.y + (area.height - mh) / 2, s: 2, clip: area };
    draw_maze(buf, grid, &g, t, None, |c| tint(c, b));
}

/// The first step from the player's tile toward the nearest pellet, found
/// by tracing the way back from the pellet.
fn toward_a_pellet(g: &MazeChase) -> Option<MazeDir> {
    let w = g.width();
    let steps = g.distances(g.player.at);
    let at = |(x, y): (usize, usize)| steps[y * w + x];
    let mut tile = (0..g.height())
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| g.pellets[y][x].is_some() && at((x, y)) != 0)
        .min_by_key(|&t| at(t))?;
    while at(tile) > 1 {
        tile = MazeDir::ALL.into_iter().filter_map(|d| g.next(tile, d)).find(|&t| at(t) + 1 == at(tile))?;
    }
    MazeDir::ALL.into_iter().find(|&d| g.next(g.player.at, d) == Some(tile))
}

/// The dino runs itself over the dunes, jumping the crystals and ducking
/// the drones, faster and faster. The world is drawn smaller than in the
/// game, to fit the card.
fn dino_dash(buf: &mut Buffer, area: Rect, t: u64, b: f32) {
    const LOOP: u64 = 20_000;
    const FRAME: u64 = 40;
    let mut g = DinoDash::seeded(11);
    g.started = true;
    for _ in 0..(t % LOOP) / FRAME {
        if let Some(key) = g.autopilot() {
            g.handle_key(key);
        }
        g.update(FRAME as f32 / 1000.0);
    }
    let mut cv = Canvas::new(area);
    let f = (cv.h as f32 / (ABOVE + BELOW)).clamp(0.4, 1.0);
    let ground = cv.h - (BELOW * f).ceil() as i32;
    draw_dunes(&mut cv, DuneView { f, ground, sky: false }, &g, t, |c| tint(c, b));
    cv.draw(buf, area);
}

/// A word cracked in three tries: each guess types out, then its marks
/// light up, and the last one opens the lock.
fn word_lock(buf: &mut Buffer, area: Rect, t: u64, b: f32) {
    const ANSWER: &str = "spark";
    const GUESSES: [&str; 3] = ["crane", "stamp", "spark"];
    const KEY: u64 = 140;
    const ROW: u64 = 5 * KEY + 650;
    let t = t % (ROW * 3 + 1800);
    // Show the last rows that fit, three at most.
    let rows = usize::from(area.height).min(3);
    let (w, gap) = if area.width >= 19 { (3, 1) } else { (1, 0) };
    let width = 5 * (w + gap) - gap;
    let left = area.x + (area.width - width.min(area.width)) / 2;
    let top = area.y + (area.height - rows as u16) / 2;
    for (i, guess) in GUESSES.iter().enumerate().skip(3 - rows) {
        let start = i as u64 * ROW;
        if t < start {
            break;
        }
        let typed = (((t - start) / KEY) as usize + 1).min(5);
        let shown = t - start >= 5 * KEY + 250;
        let y = top + (i + rows - 3) as u16;
        for (j, mark) in marks(guess, ANSWER).into_iter().enumerate().take(typed) {
            let bg = if shown { mark_color(mark) } else { Color::Rgb(64, 66, 92) };
            let ink = if shown && mark == Mark::Absent { MUTED } else { WHITE };
            let letter = guess.as_bytes()[j].to_ascii_uppercase() as char;
            let cell = if w == 3 { format!(" {letter} ") } else { letter.to_string() };
            put(buf, area, left + j as u16 * (w + gap), y, &cell, Style::new().fg(tint(ink, b)).bg(tint(bg, b)));
        }
    }
}

/// A Sudoku filling itself in, one digit at a time, as many of its bands
/// of three rows as fit.
fn sudoku(buf: &mut Buffer, area: Rect, t: u64, b: f32) {
    const STEP: u64 = 180;
    // A valid grid from the usual shifting pattern, its digits renamed.
    const NAMES: [u8; 9] = [5, 3, 8, 1, 9, 4, 7, 2, 6];
    let digit = |r: usize, c: usize| NAMES[(r * 3 + r / 3 + c) % 9];
    let bands = match area.height {
        11.. => 3,
        7.. => 2,
        _ => 1,
    };
    let rows = bands * 3;
    let wide = area.width >= 21;
    // Cells left blank at the start, filled in a scrambled order.
    let blank: Vec<usize> = (0..rows * 9).filter(|i| (i * 7 + i / 9) % 5 < 3).collect();
    let order = |k: usize| blank[(k * 13) % blank.len()];
    let t = t % ((blank.len() as u64 + 8) * STEP);
    let filled = ((t / STEP) as usize).min(blank.len());
    let shown: Vec<usize> = (0..filled).map(order).collect();
    let line_w: u16 = if wide { 21 } else { 11 };
    let left = area.x + area.width.saturating_sub(line_w) / 2;
    let top = area.y + (area.height - (rows + bands - 1) as u16).min(area.height) / 2;
    for band in 0..bands {
        for rr in 0..3 {
            let r = band * 3 + rr;
            let y = top + (r + band) as u16;
            let mut x = left;
            for c in 0..9 {
                if c > 0 && c % 3 == 0 {
                    put(buf, area, x + u16::from(wide), y, "│", fg(tint(FAINT, b)));
                    x += if wide { 2 } else { 1 } + u16::from(wide);
                }
                let i = r * 9 + c;
                let given = !blank.contains(&i);
                let ink = if given {
                    TEXT
                } else if shown.last() == Some(&i) {
                    WHITE
                } else {
                    ACCENT
                };
                let d = if given || shown.contains(&i) { digit(r, c).to_string() } else { "·".into() };
                let ink = if d == "·" { FAINT } else { ink };
                put(buf, area, x, y, &d, fg(tint(ink, b)));
                x += if wide { 2 } else { 1 };
            }
            if band + 1 < bands && rr == 2 {
                let rule = if wide { "──────┼───────┼──────" } else { "───┼───┼───" };
                put(buf, area, left, y + 1, rule, fg(tint(FAINT, b)));
            }
        }
    }
}

/// A swarm swaying side to side while a ship below shoots its drones down
/// one by one.
fn star_swarm(buf: &mut Buffer, area: Rect, t: u64, b: f32) {
    const SHOT: u64 = 700;
    let mut cv = Canvas::new(area);
    let (w, h) = (cv.w, cv.h);
    let rows = ((h - 6) / 3).clamp(1, 3) as usize;
    let cols = ((w - 4) / 5).clamp(1, 6) as usize;
    let n = rows * cols;
    let t = t % ((n as u64 + 2) * SHOT);
    let (done, phase) = ((t / SHOT) as usize, t % SHOT);
    // A step through the drones that visits each once.
    let skip = [5, 7, 11, 13].into_iter().find(|p| !n.is_multiple_of(*p)).unwrap_or(1);
    let target = |k: usize| (k * skip) % n;
    let sway = (tri(t as f64 / 400.0, 0.0, 3.0)).round() as i32;
    let ox = (w - (cols as i32 * 5 - 2)) / 2 - 1 + sway;
    let at = |i: usize| (ox + (i % cols) as i32 * 5, 1 + (i / cols) as i32 * 3);
    let downed = |i: usize| (0..done.min(n)).any(|k| target(k) == i) || (done < n && target(done) == i && phase >= 550);
    for i in (0..n).filter(|&i| !downed(i)) {
        let (x, y) = at(i);
        let (body, core) = DRONES[(i / cols).min(2)];
        let art = &DRONE_ART[(i / cols).min(2)][usize::from((t / 400) % 2 == 1)];
        // Every other pixel of the full drone, to fit three a row.
        for (dy, row) in art.iter().enumerate().step_by(2) {
            for (dx, ch) in row.bytes().enumerate().filter(|(dx, _)| dx % 2 == 0) {
                if ch != b'.' {
                    cv.set(x + dx as i32 / 2, y + dy as i32 / 2, tint(if ch == b'o' { core } else { body }, b));
                }
            }
        }
    }
    let ship_x = |k: usize| at(target(k.min(n - 1))).0 + 1;
    let x = if done == 0 || done >= n {
        ship_x(done.min(n - 1))
    } else {
        let p = ease_out((phase as f32 / 300.0).min(1.0));
        let (from, to) = (ship_x(done - 1), ship_x(done));
        from + ((to - from) as f32 * p).round() as i32
    };
    let ship = tint(Color::Rgb(80, 220, 180), b);
    cv.rect(x - 1, h - 2, 3, 1, ship);
    cv.set(x, h - 3, ship);
    if done < n && (300..550).contains(&phase) {
        let (_, ty) = at(target(done));
        let y = h - 4 - ((h - 4 - ty) as f32 * (phase - 300) as f32 / 250.0) as i32;
        cv.rect(x, y, 1, 2, tint(WHITE, b));
    }
    if done < n && phase >= 550 {
        let (tx, ty) = at(target(done));
        for (dx, dy) in [(-1, -1), (3, -1), (-1, 2), (3, 2)] {
            cv.set(tx + dx, ty + dy, tint(Color::Rgb(250, 205, 90), b));
        }
    }
    cv.draw(buf, area);
}

/// A chicken hops up the card while cars sweep in alternating directions.
fn chicken_hope(buf: &mut Buffer, area: Rect, t: u64, b: f32) {
    let mut cv = Canvas::new(area);
    let (w, h) = (cv.w, cv.h);
    if w < 8 || h < 5 { return; }
    cv.rect(1, 0, w - 2, h, tint(GRASS, b));
    let band = (h / 4).max(2);
    for lane in 0..3 {
        let y = h - 2 - (lane + 1) * band;
        if y < 0 {
            break;
        }
        cv.rect(1, y, w - 2, band - 1, tint(ROAD, b));
        if lane == 0 {
            continue;
        }
        let dir = if lane % 2 == 0 { 1.0 } else { -1.0 };
        let span = w - 2;
        let period = 85 + lane as u64 * 15;
        let shift = (t % (period * span as u64)) as f32 / period as f32 * dir;
        let color = tint(CAR_COLORS[lane as usize], b);
        let road = tint(ROAD, b);
        for j in 0..2 {
            let start = (j * span / 2 + lane * 3) as f32 + shift;
            let left = start.floor() as i32;
            let mix_edge = start - left as f32;
            for dx in 0..4 {
                let weight = match dx {
                    0 => 1.0 - mix_edge,
                    3 => mix_edge,
                    _ => 1.0,
                };
                if weight > 0.0 {
                    cv.set(1 + (left + dx).rem_euclid(span), y, mix(road, color, weight));
                }
            }
        }
    }
    let t = t % 3000;
    let travel = (t as f32 / 2400.0).min(1.0);
    let lift = if travel < 1.0 { ((t % 400) as f32 / 400.0 * std::f32::consts::PI).sin() } else { 0.0 };
    let y = h - 2 - ((h - 4) as f32 * travel + lift).round() as i32;
    let x = w / 2;
    cv.rect(x - 1, y, 3, 1, tint(FEATHERS, b));
    cv.set(x + 1, y - 1, tint(COMB, b));
    cv.set(x + 2, y, tint(BEAK, b));
    cv.draw(buf, area);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Scenes write straight into the buffer, so check they never paint
    /// outside their box, at any size or moment.
    #[test]
    fn scenes_stay_inside_their_area() {
        for game in 0..POSTER.len() {
            for (w, h) in [(8, 3), (12, 4), (20, 5), (20, 7), (26, 9), (36, 13), (60, 20)] {
                for t in [0, 35, 199, 480, 777, 1500, 2600, 3220, 5000, 12_345, 600_000] {
                    let outer = Rect::new(0, 0, w + 4, h + 4);
                    let area = Rect::new(2, 2, w, h);
                    let blank = Buffer::empty(outer);
                    let mut buf = Buffer::empty(outer);
                    draw(game, &mut buf, area, t, 1.0);
                    for (x, y, _) in blank.diff(&buf) {
                        assert!(area.contains((x, y).into()), "game {game} {w}x{h} t={t} drew at {x},{y}");
                    }
                }
            }
        }
    }

    #[test]
    fn scenes_move() {
        for (game, poster) in POSTER.into_iter().enumerate() {
            let area = Rect::new(0, 0, 20, 7);
            // Selecting a card must start visible motion within a quarter second.
            let mut a = Buffer::empty(area);
            let mut b = Buffer::empty(area);
            draw(game, &mut a, area, poster, 1.0);
            draw(game, &mut b, area, poster + 250, 1.0);
            assert_ne!(a, b, "game {game} does not move right after selection");
        }
    }

    #[test]
    fn slide_matches_the_game_rules() {
        assert_eq!(slide([2, 2, 4, 8]).0, [4, 4, 8, 0]);
        assert_eq!(slide([2, 2, 2, 2]).0, [4, 4, 0, 0]);
        assert_eq!(slide([0, 4, 0, 4]), ([8, 0, 0, 0], [0, 0, 0, 0], [true, false, false, false]));
    }
}
