use super::{
    pixels::Canvas,
    theme::{ACCENT, CORAL, FAINT, MUTED, TEXT, WHITE, bold, center, fg, fill, mix, pulse, put, stats},
};
use crate::games::tic_tac_toe::{TicTacToe, winning_line};
use ratatui::{
    Frame,
    buffer::Buffer,
    layout::Rect,
    style::Color,
    text::{Line, Span},
};

pub const KEYS: &[(&str, &str)] = &[("1-9", "place"), ("r", "restart"), ("esc", "library"), ("q", "quit")];

const WIN_BG: Color = Color::Rgb(40, 44, 58);

pub fn status(g: &TicTacToe) -> Line<'static> {
    let cpu = g.cpu.map(|(mark, _)| mark);
    match (g.outcome, cpu) {
        (Some('D'), _) => stats(&[("RESULT", "DRAW".into())]),
        (Some(w), Some(c)) => stats(&[("WINNER", if w == c { "CPU" } else { "YOU" }.into())]),
        (Some(w), None) => stats(&[("WINNER", w.to_string())]),
        (None, Some(c)) => stats(&[("YOU", other(c).to_string()), ("TURN", g.turn.to_string())]),
        (None, None) => stats(&[("TURN", g.turn.to_string())]),
    }
}

fn other(mark: char) -> char {
    if mark == 'X' { 'O' } else { 'X' }
}

fn mark_color(mark: char) -> Color {
    if mark == 'X' { ACCENT } else { CORAL }
}

/// Cells stay square-ish and take the largest size that fits; X and O are drawn
/// to scale. Empty cells show the key that claims them.
pub fn render(frame: &mut Frame, area: Rect, g: &TicTacToe, ms: u64) {
    // Two extra rows under the grid for the turn/result line.
    let found = [9u16, 7, 5, 3, 1].iter().find_map(|&ch| {
        let cw = 2 * ch + 1;
        center(area, 3 * cw + 2, 3 * ch + 4).map(|r| (r, cw, ch))
    });
    let Some((stage, cw, ch)) = found else {
        return super::too_small(frame, area, (11, 7));
    };
    let buf = frame.buffer_mut();
    let grid = Rect { height: stage.height - 2, ..stage };
    let line = fg(MUTED);
    let (v1, v2) = (grid.x + cw, grid.x + 2 * cw + 1);
    for y in grid.top()..grid.bottom() {
        put(buf, grid, v1, y, "│", line);
        put(buf, grid, v2, y, "│", line);
    }
    for y in [grid.y + ch, grid.y + 2 * ch + 1] {
        for x in grid.left()..grid.right() {
            put(buf, grid, x, y, if x == v1 || x == v2 { "┼" } else { "─" }, line);
        }
    }
    let win = winning_line(&g.board);
    for (i, &mark) in g.board.iter().enumerate() {
        let cell = Rect::new(grid.x + (i % 3) as u16 * (cw + 1), grid.y + (i / 3) as u16 * (ch + 1), cw, ch);
        if mark == ' ' {
            let hint = (i + 1).to_string();
            put(buf, cell, cell.x + cw / 2, cell.y + ch / 2, &hint, fg(FAINT));
            continue;
        }
        let mut color = mark_color(mark);
        if win.is_some_and(|w| w.contains(&i)) {
            fill(buf, cell, WIN_BG);
            color = mix(color, WHITE, 0.6 * pulse(ms, 900));
        }
        if ch >= 5 {
            draw_big_mark(buf, cell, mark, color);
        } else {
            draw_mark(buf, cell, mark, color);
        }
    }
    let cpu = g.cpu.map(|(mark, _)| mark);
    let replay = Span::styled("  r to replay", fg(MUTED));
    let message: Vec<Span> = match (g.outcome, cpu) {
        (Some('D'), _) => vec![Span::styled("Draw!", bold(TEXT)), replay],
        (Some(w), Some(c)) if w == c => vec![Span::styled("CPU wins", bold(mark_color(w))), replay],
        (Some(w), Some(_)) => vec![Span::styled("You win!", bold(mark_color(w))), replay],
        (Some(w), None) => vec![Span::styled(format!("{w} wins!"), bold(mark_color(w))), replay],
        (None, Some(c)) if g.turn == c => vec![
            Span::styled("CPU", bold(mark_color(c))),
            // Dots fill in while it thinks; the width stays fixed so nothing shifts.
            Span::styled(format!(" is thinking{:<3}", ".".repeat((ms / 150 % 4) as usize)), fg(MUTED)),
        ],
        (None, Some(_)) => vec![
            Span::styled("Your move", bold(mark_color(g.turn))),
            Span::styled(" · press 1–9", fg(MUTED)),
        ],
        (None, None) => vec![
            Span::styled(g.turn.to_string(), bold(mark_color(g.turn))),
            Span::styled(" to move · press 1–9", fg(MUTED)),
        ],
    };
    let message = Line::from(message);
    let x = area.x + area.width.saturating_sub(message.width() as u16) / 2;
    buf.set_line(x, stage.bottom() - 1, &message, area.right() - x);
}

/// X or O in box-drawing characters, for cells up to three rows tall.
pub fn draw_mark(buf: &mut Buffer, r: Rect, mark: char, c: Color) {
    let rows: &[&str] = match (mark, r.height >= 3 && r.width >= 5) {
        ('X', true) => &["╲ ╱", " ╳ ", "╱ ╲"],
        (_, true) => &["╭─╮", "│ │", "╰─╯"],
        ('X', false) => &["X"],
        _ => &["O"],
    };
    let y0 = r.y + r.height.saturating_sub(rows.len() as u16) / 2;
    for (i, row) in rows.iter().enumerate() {
        let w = row.chars().count() as u16;
        put(buf, r, r.x + r.width.saturating_sub(w) / 2, y0 + i as u16, row, bold(c));
    }
}

/// X or O drawn in half-block pixels to fill a large cell. Each pixel is
/// sampled 4×4 and lit when at least half covered, which keeps small rings
/// round and stroke ends clean.
fn draw_big_mark(buf: &mut Buffer, r: Rect, mark: char, c: Color) {
    let mut cv = Canvas::new(r);
    // Centre on a pixel boundary in both axes so the shape is symmetric.
    let (w, h) = ((cv.w / 2 * 2) as f32, cv.h as f32);
    let rad = (w / 2.0 - 1.5).min(h / 2.0 - 1.5);
    let half = (rad * 0.32).max(1.0) / 2.0;
    let arm = rad - half;
    let inside = |x: f32, y: f32| {
        if mark == 'X' {
            // Two strokes with rounded ends: distance to each diagonal segment.
            let along = |u: f32| u.clamp(-arm, arm);
            let d1 = ((x - along((x + y) / 2.0)).powi(2) + (y - along((x + y) / 2.0)).powi(2)).sqrt();
            let d2 = ((x - along((x - y) / 2.0)).powi(2) + (y + along((x - y) / 2.0)).powi(2)).sqrt();
            d1.min(d2) <= half
        } else {
            ((x * x + y * y).sqrt() - arm).abs() <= half
        }
    };
    for py in 0..cv.h {
        for px in 0..cv.w {
            let hits = (0..16)
                .filter(|s| {
                    let x = px as f32 + (s % 4) as f32 / 4.0 + 0.125 - w / 2.0;
                    let y = py as f32 + (s / 4) as f32 / 4.0 + 0.125 - h / 2.0;
                    inside(x, y)
                })
                .count();
            if hits >= 8 {
                cv.set(px, py, c);
            }
        }
    }
    cv.draw(buf, r);
}
