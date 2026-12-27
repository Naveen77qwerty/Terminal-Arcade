//! The Word Lock screen: six rows of letter tiles, a line for notices, and
//! a keyboard showing what each letter has been marked. Tiles are as large
//! as fit; the larger ones have half-block tops and bottoms, so they look
//! like rounded blocks with a gap between rows.

use super::theme::{ACCENT, CORAL, GOLD, MUTED, TEXT, WHITE, bold, center, fg, put, stats};
use crate::games::word_lock::{HINTS, LENGTH, Mark, TRIES, WordLock};
use ratatui::{
    Frame,
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
};

pub const KEYS: &[(&str, &str)] = &[("a-z", "type"), ("enter", "guess"), ("⌫", "delete"), ("tab/?", "hint"), ("esc", "library")];

const EXACT: Color = Color::Rgb(40, 170, 150);
const PRESENT: Color = Color::Rgb(150, 90, 220);
const ABSENT: Color = Color::Rgb(52, 54, 70);
const EMPTY: Color = Color::Rgb(30, 31, 42);
/// The row being typed: its empty tiles, and tiles with a letter.
const OPEN: Color = Color::Rgb(40, 42, 58);
const TYPED: Color = Color::Rgb(64, 66, 92);
const KEY: Color = Color::Rgb(46, 48, 66);
const ROWS: [&str; 3] = ["qwertyuiop", "asdfghjkl", "zxcvbnm"];

pub fn status(g: &WordLock) -> Line<'static> {
    let tries = if g.won || g.lost { g.guesses.len() } else { g.guesses.len() + 1 };
    stats(&[("TRY", format!("{tries}/{TRIES}")), ("HINTS", (HINTS - g.hinted.len()).to_string())])
}

/// A tile's colour for a mark.
pub fn color(mark: Mark) -> Color {
    match mark {
        Mark::Exact => EXACT,
        Mark::Present => PRESENT,
        Mark::Absent => ABSENT,
    }
}

/// Tile sizes, largest first: width, rows of solid colour, and whether it
/// has half-block caps above and below.
const TILES: [(u16, u16, bool); 3] = [(7, 3, true), (5, 1, true), (3, 1, false)];

/// Draw one tile with its top-left corner at (`x`, `y`).
pub fn tile(buf: &mut Buffer, clip: Rect, (x, y): (u16, u16), (w, body, caps): (u16, u16, bool), letter: char, bg: Color, ink: Style) {
    let top = y + u16::from(caps);
    if caps {
        put(buf, clip, x, y, &"▄".repeat(w.into()), fg(bg));
        put(buf, clip, x, top + body, &"▀".repeat(w.into()), fg(bg));
    }
    for dy in 0..body {
        put(buf, clip, x, top + dy, &" ".repeat(w.into()), Style::new().bg(bg));
    }
    put(buf, clip, x + w / 2, top + body / 2, &letter.to_ascii_uppercase().to_string(), ink.bg(bg));
}

pub fn render(frame: &mut Frame, area: Rect, g: &WordLock) {
    let buf = frame.buffer_mut();
    // Each layout: the tile, the gap between columns, and the size of the
    // whole screen: tiles, a notice line and three rows of keys.
    let layout = TILES.into_iter().find_map(|t @ (w, body, caps)| {
        let pitch = body + 2 * u16::from(caps);
        let gap = u16::from(w > 3);
        let size = (LENGTH as u16 * (w + gap) - gap, TRIES as u16 * pitch + 4);
        center(area, size.0.max(30), size.1).map(|r| (r, t, gap, pitch))
    });
    let Some((r, t, gap, pitch)) = layout else {
        return super::too_small(frame, area, (30, TRIES as u16 + 4));
    };
    let grid_w = LENGTH as u16 * (t.0 + gap) - gap;
    let left = r.x + (r.width - grid_w) / 2;
    for row in 0..TRIES {
        let y = r.y + row as u16 * pitch;
        for col in 0..LENGTH {
            let x = left + col as u16 * (t.0 + gap);
            let (letter, bg, ink) = match g.guesses.get(row) {
                Some((word, marks)) => {
                    let ink = if marks[col] == Mark::Absent { fg(MUTED) } else { bold(WHITE) };
                    (word.as_bytes()[col] as char, color(marks[col]), ink)
                }
                None if row == g.guesses.len() && !g.won => match g.typed.as_bytes().get(col) {
                    Some(&b) => (b as char, TYPED, bold(TEXT)),
                    None if g.hinted.contains(&col) => (g.answer.as_bytes()[col] as char, OPEN, bold(GOLD)),
                    None => (' ', OPEN, fg(TEXT)),
                },
                None => (' ', EMPTY, fg(TEXT)),
            };
            tile(buf, area, (x, y), t, letter, bg, ink);
        }
    }
    let notice_y = r.y + TRIES as u16 * pitch;
    let notice = if g.won {
        Line::from(vec![
            Span::styled(format!("Cracked in {}! ", g.guesses.len()), bold(ACCENT)),
            Span::styled("enter new word", fg(MUTED)),
        ])
    } else if g.lost {
        Line::from(vec![
            Span::styled(format!("It was {} ", g.answer.to_uppercase()), bold(CORAL)),
            Span::styled("enter new word", fg(MUTED)),
        ])
    } else {
        Line::from(Span::styled(g.notice.unwrap_or(""), bold(GOLD)))
    };
    let w = (notice.width() as u16).min(area.width);
    buf.set_line(area.x + (area.width - w) / 2, notice_y, &notice, w);
    keyboard(buf, area, Rect { y: notice_y + 1, height: 3, ..r }, g);
}

/// Three rows of keys, each coloured by the best mark its letter has had.
fn keyboard(buf: &mut Buffer, clip: Rect, area: Rect, g: &WordLock) {
    let gap = u16::from(area.width >= 39);
    for (i, row) in ROWS.iter().enumerate() {
        let w = row.len() as u16 * (3 + gap) - gap;
        let mut x = area.x + area.width.saturating_sub(w) / 2;
        for c in row.chars() {
            let (bg, ink) = match g.letter(c) {
                Some(Mark::Absent) => (ABSENT, Style::new().fg(Color::Rgb(90, 92, 110))),
                Some(m) => (color(m), Style::new().fg(WHITE).add_modifier(Modifier::BOLD)),
                None => (KEY, Style::new().fg(TEXT)),
            };
            put(buf, clip, x, area.y + i as u16, &format!(" {} ", c.to_ascii_uppercase()), ink.bg(bg));
            x += 3 + gap;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyCode;
    use ratatui::{Terminal, backend::TestBackend};

    fn screen(g: &WordLock, w: u16, h: u16) -> Buffer {
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| render(f, f.area(), g)).unwrap();
        t.backend().buffer().clone()
    }

    fn text(buf: &Buffer) -> String {
        buf.content().iter().map(|c| c.symbol()).collect()
    }

    fn play(g: &mut WordLock, word: &str) {
        for c in word.chars() {
            g.handle_key(KeyCode::Char(c));
        }
        g.handle_key(KeyCode::Enter);
    }

    #[test]
    fn guesses_show_their_marks_on_tiles_and_keys() {
        let mut g = WordLock::with_answer("crane");
        play(&mut g, "trace");
        for (w, h) in [(38, 12), (78, 22), (120, 40)] {
            let buf = screen(&g, w, h);
            for color in [EXACT, PRESENT, ABSENT] {
                assert!(buf.content().iter().any(|c| c.bg == color || c.fg == color), "{w}x{h}");
            }
            assert!(text(&buf).contains(" T "), "the keyboard at {w}x{h}");
        }
        assert!(text(&screen(&g, 29, 10)).contains("too small"));
    }

    #[test]
    fn the_typed_word_notices_and_the_end_show() {
        let mut g = WordLock::with_answer("crane");
        play(&mut g, "zzzzz");
        assert!(text(&screen(&g, 78, 22)).contains("Not in the word list"));
        g.typed.clear();
        play(&mut g, "crane");
        assert!(text(&screen(&g, 78, 22)).contains("Cracked in 1!"));
        let mut g = WordLock::with_answer("crane");
        for _ in 0..TRIES {
            play(&mut g, "ghost");
        }
        assert!(text(&screen(&g, 78, 22)).contains("It was CRANE"));
    }
}
