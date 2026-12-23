use super::{
    cards,
    theme::{FAINT, MUTED, SHADOW, TEXT, bold, ease_out, fg, mix, put, stats},
};
use crate::app::GAMES;
use ratatui::{
    Frame,
    buffer::Buffer,
    layout::{Margin, Rect},
    style::Color,
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Widget},
};

pub const KEYS: &[(&str, &str)] = &[("←↑↓→", "select"), ("enter", "play"), ("esc", "home"), ("q", "quit")];

/// Per-game card details, in the same order as `GAMES`.
struct Meta {
    tagline: &'static str,
    players: &'static str,
    color: Color,
}

const META: [Meta; 8] = [
    Meta { tagline: "Eat, grow longer, never bite your own tail", players: "1P", color: Color::Rgb(120, 230, 110) },
    Meta { tagline: "Three in a row wins. Play the CPU or a friend", players: "1-2P", color: Color::Rgb(255, 130, 120) },
    Meta { tagline: "First to five points. Play the CPU or a friend", players: "1-2P", color: Color::Rgb(250, 210, 90) },
    Meta { tagline: "Fit the falling pieces, clear full lines", players: "1P", color: Color::Rgb(180, 130, 255) },
    Meta { tagline: "Slide the tiles, merge pairs, reach 2048", players: "1P", color: Color::Rgb(245, 160, 80) },
    Meta { tagline: "Read the numbers, flag every mine", players: "1P", color: Color::Rgb(110, 170, 255) },
    Meta { tagline: "Checkmate the CPU, from Easy to Hard", players: "1P", color: Color::Rgb(220, 224, 240) },
    Meta { tagline: "Pieces crumble to sand; join a colour wall to wall", players: "1P", color: Color::Rgb(222, 184, 135) },
];

const GAP: u16 = 2;
const LIFT: u16 = 1;
const SHADOW_W: u16 = 1;
const MIN_W: u16 = 22;
const MAX_W: u16 = 40;
const MIN_H: u16 = 7;
const MAX_H: u16 = 16;
const DETAILS_H: u16 = 2;
/// Time for a newly selected card to ease up to full colour, and the moment it lifts.
const EASE_MS: f32 = 220.0;
const LIFT_MS: u64 = 60;

/// The game's theme colour.
pub fn color(game: usize) -> Color {
    META[game].color
}

pub fn status() -> Line<'static> {
    stats(&[("GAMES", GAMES.len().to_string())])
}

/// Columns that fit in an inner width of `width`: `n` cards, the gaps between
/// them, and one column for the selected card's shadow.
pub fn columns(width: u16) -> usize {
    (2..=3).rev().find(|&n| width >= n * MIN_W + (n - 1) * GAP + SHADOW_W).unwrap_or(1) as usize
}

/// The cards on the selected card's page, at their resting positions.
struct Grid {
    cards: Vec<(usize, Rect)>,
    page: usize,
    pages: usize,
}

/// `None` if not even one card fits.
fn layout(area: Rect, selected: usize) -> Option<Grid> {
    let cols = columns(area.width);
    let rows = GAMES.len().div_ceil(cols);
    let grid_h = area.height.saturating_sub(DETAILS_H);
    if grid_h < MIN_H + LIFT || area.width < MIN_W + SHADOW_W {
        return None;
    }
    let visible = rows.min((grid_h / (MIN_H + LIFT)) as usize);
    let card_w = ((area.width - SHADOW_W - GAP * (cols as u16 - 1)) / cols as u16).min(MAX_W);
    // Keep cards landscape: about 2.5 columns per row, as cells are tall.
    let card_h = (grid_h / visible as u16 - LIFT).min(MAX_H).min(card_w * 2 / 5 + 1).max(MIN_H);
    let pages = rows.div_ceil(visible);
    let page = selected / cols / visible;
    let first = page * visible;
    let shown = visible.min(rows - first);
    let total_w = card_w * cols as u16 + GAP * (cols as u16 - 1) + SHADOW_W;
    let total_h = (card_h + LIFT) * shown as u16;
    let x0 = area.x + (area.width - total_w) / 2;
    let y0 = area.y + (grid_h - total_h) / 2;
    let cards = (first * cols..((first + shown) * cols).min(GAMES.len()))
        .map(|i| {
            let (r, c) = ((i / cols - first) as u16, (i % cols) as u16);
            let rect = Rect::new(x0 + c * (card_w + GAP), y0 + r * (card_h + LIFT) + LIFT, card_w, card_h);
            (i, rect)
        })
        .collect();
    Some(Grid { cards, page, pages })
}

/// `anim` is the time in ms since `selected` was chosen.
pub fn render(frame: &mut Frame, area: Rect, selected: usize, anim: u64) {
    let Some(Grid { cards, page, pages }) = layout(area, selected) else {
        return super::too_small(frame, area, (MIN_W + SHADOW_W, MIN_H + LIFT + DETAILS_H));
    };
    let buf = frame.buffer_mut();
    for &(i, rect) in cards.iter().filter(|(i, _)| *i != selected) {
        card(buf, rect, i, 0.0, cards::POSTER[i]);
    }
    if let Some(&(i, rest)) = cards.iter().find(|(i, _)| *i == selected) {
        // The selected card lifts a row and casts a shadow, while its colour
        // eases up and its scene plays on from the idle frame.
        let k = ease_out(anim as f32 / EASE_MS);
        let rect = if anim >= LIFT_MS {
            shadow(buf, area, Rect { y: rest.y - LIFT, ..rest });
            Rect { y: rest.y - LIFT, ..rest }
        } else {
            rest
        };
        card(buf, rect, i, k, cards::POSTER[i] + anim);
    }
    details(buf, area, selected, page, pages);
}

/// One card: the game name set into the top edge, player count in the bottom
/// edge, and the scene inside. `k` runs from 0 (idle) to 1 (fully selected).
fn card(buf: &mut Buffer, rect: Rect, i: usize, k: f32, t: u64) {
    let meta = &META[i];
    let selected = k > 0.0;
    let name = if selected {
        Span::styled(format!(" ▸ {} ", GAMES[i].to_uppercase()), bold(mix(MUTED, meta.color, k)))
    } else {
        Span::styled(format!(" {} ", GAMES[i].to_uppercase()), fg(MUTED))
    };
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(mix(FAINT, meta.color, k)))
        .title_top(Line::from(name))
        .title_bottom(Line::from(Span::styled(format!(" {} ", meta.players), fg(mix(FAINT, MUTED, 0.5 + k / 2.0)))).right_aligned());
    let art = block.inner(rect).inner(Margin { horizontal: 1, vertical: 0 });
    Clear.render(rect, buf);
    block.render(rect, buf);
    cards::draw(i, buf, art, t, 0.35 + 0.65 * k);
}

/// A drop shadow one cell right and down: a full-block column on the right and
/// a top-half row underneath, which are about equally thick on screen.
pub fn shadow(buf: &mut Buffer, clip: Rect, r: Rect) {
    for y in r.y + 1..r.bottom() {
        put(buf, clip, r.right(), y, "█", fg(SHADOW));
    }
    for x in r.x + 1..=r.right() {
        put(buf, clip, x, r.bottom(), "▀", fg(SHADOW));
    }
}

/// The selected game's tagline under the grid, with a page marker if needed.
fn details(buf: &mut Buffer, area: Rect, selected: usize, page: usize, pages: usize) {
    let meta = &META[selected];
    let name = Span::styled(GAMES[selected].to_uppercase(), bold(meta.color));
    let tagline = Span::styled(format!("  {}", meta.tagline), fg(TEXT));
    let players = Span::styled(
        format!(
            "  ·  {}",
            match meta.players {
                "1P" => "1 player",
                "2P" => "2 players",
                _ => "1 or 2 players",
            }
        ),
        fg(MUTED),
    );
    let paging = Span::styled(
        if pages > 1 { format!("  ·  page {}/{}", page + 1, pages) } else { String::new() },
        fg(MUTED),
    );
    // Use the richest version that fits the width.
    let line = [
        vec![name.clone(), tagline.clone(), players, paging.clone()],
        vec![name.clone(), tagline.clone(), paging.clone()],
        vec![Span::styled(meta.tagline, fg(TEXT)), paging.clone()],
        vec![name, paging],
    ]
    .into_iter()
    .map(Line::from)
    .find(|l| l.width() <= area.width as usize)
    .unwrap_or_default();
    let y = area.bottom().saturating_sub(1);
    let x = area.x + (area.width.saturating_sub(line.width() as u16)) / 2;
    if y >= area.y {
        buf.set_line(x, y, &line, area.right().saturating_sub(x));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    fn frame(w: u16, h: u16, selected: usize, anim: u64) -> Buffer {
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| render(f, f.area(), selected, anim)).unwrap();
        t.backend().buffer().clone()
    }

    #[test]
    fn only_the_selected_card_moves() {
        for (w, h) in [(78, 22), (118, 38), (60, 30), (40, 40), (198, 58)] {
            for selected in 0..GAMES.len() {
                let cards = layout(Rect::new(0, 0, w, h), selected).unwrap().cards;
                let rest = cards.iter().find(|(i, _)| *i == selected).unwrap().1;
                // The lifted card plus its shadow.
                let zone = Rect { y: rest.y - 1, width: rest.width + 1, ..rest };
                let a = frame(w, h, selected, 400);
                let mut moved = false;
                for anim in [550, 700, 1000, 1300] {
                    let b = frame(w, h, selected, anim);
                    for (x, y, _) in a.diff(&b) {
                        moved = true;
                        assert!(zone.contains((x, y).into()), "{w}x{h} card {selected}: ({x},{y}) changed outside the card");
                    }
                }
                assert!(moved, "{w}x{h} card {selected} is static");
            }
        }
    }

    #[test]
    fn selecting_lifts_the_card() {
        let cards = layout(Rect::new(0, 0, 78, 22), 0).unwrap().cards;
        let rest = cards[0].1;
        let before = frame(78, 22, 0, 0);
        let after = frame(78, 22, 0, 500);
        assert_eq!(before[(rest.x, rest.y)].symbol(), "╭");
        assert_eq!(after[(rest.x, rest.y - 1)].symbol(), "╭");
    }

    #[test]
    fn every_card_shows_at_80x24_on_its_page() {
        for (i, name) in GAMES.iter().enumerate() {
            let buf = frame(78, 22, i, 500);
            let text: String = buf.content().iter().map(|c| c.symbol()).collect();
            assert!(text.contains(&format!("▸ {}", name.to_uppercase())), "{name} missing");
        }
    }

    #[test]
    fn short_terminals_page_to_the_selected_card() {
        let Grid { cards, page, pages } = layout(Rect::new(0, 0, 78, 12), 5).unwrap();
        assert_eq!((page, pages), (1, 3));
        assert!(cards.iter().any(|(i, _)| *i == 5));
    }

    #[test]
    fn columns_follow_width() {
        assert_eq!(columns(78), 3);
        assert_eq!(columns(60), 2);
        assert_eq!(columns(30), 1);
    }
}
