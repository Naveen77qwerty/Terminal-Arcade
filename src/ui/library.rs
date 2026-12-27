use super::{
    cards,
    theme::{ACCENT, FAINT, MUTED, SHADOW, TEXT, bold, ease_out, fg, mix, put, stats},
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

pub const KEYS: &[(&str, &str)] =
    &[("←↑↓→", "select"), ("enter", "play"), ("/", "search"), ("esc", "home"), ("q", "quit")];
pub const SEARCH_KEYS: &[(&str, &str)] =
    &[("type", "a name"), ("←↑↓→", "select"), ("enter", "play"), ("esc", "stop searching")];

/// Per-game card details, in the same order as `GAMES`.
struct Meta {
    tagline: &'static str,
    players: &'static str,
    color: Color,
}

const META: [Meta; 16] = [
    Meta { tagline: "Eat, grow longer, never bite your own tail", players: "1P", color: Color::Rgb(120, 230, 110) },
    Meta { tagline: "Three in a row wins. Play the CPU or a friend", players: "1-2P", color: Color::Rgb(255, 130, 120) },
    Meta { tagline: "First to five points. Play the CPU or a friend", players: "1-2P", color: Color::Rgb(250, 210, 90) },
    Meta { tagline: "Fit the falling pieces, clear full lines", players: "1P", color: Color::Rgb(180, 130, 255) },
    Meta { tagline: "Slide the tiles, merge pairs, reach 2048", players: "1P", color: Color::Rgb(245, 160, 80) },
    Meta { tagline: "Read the numbers, flag every mine", players: "1P", color: Color::Rgb(110, 170, 255) },
    Meta { tagline: "Checkmate the CPU, Easy to Hard, or a friend", players: "1-2P", color: Color::Rgb(220, 224, 240) },
    Meta { tagline: "Pieces crumble to sand; join a colour wall to wall", players: "1P", color: Color::Rgb(222, 184, 135) },
    Meta { tagline: "Slide the winding arrows off; mind what's ahead", players: "1P", color: Color::Rgb(250, 130, 190) },
    Meta { tagline: "Split the grid into boxes, each as big as its number", players: "1P", color: Color::Rgb(120, 200, 230) },
    Meta { tagline: "Clear the maze of pellets before the ghosts catch you", players: "1P", color: Color::Rgb(190, 235, 90) },
    Meta { tagline: "Race a dino across night dunes. Jump crystals, duck drones", players: "1P", color: Color::Rgb(240, 120, 255) },
    Meta { tagline: "Crack the hidden five-letter word in six tries", players: "1P", color: Color::Rgb(70, 210, 170) },
    Meta { tagline: "Fill every row, column and box with 1 to 9", players: "1P", color: Color::Rgb(130, 140, 255) },
    Meta { tagline: "Blast the marching drone swarm before it lands", players: "1P", color: Color::Rgb(255, 85, 110) },
    Meta { tagline: "Hop the traffic, reach the far bank, and try again", players: "1P", color: Color::Rgb(255, 220, 120) },
];

const GAP: u16 = 2;
const LIFT: u16 = 1;
const SHADOW_W: u16 = 1;
const MIN_W: u16 = 22;
const MAX_COLS: usize = 5;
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

/// Columns for `count` cards in an inner width of `width`. `n` columns fit
/// `n` cards, the gaps between them, and a margin each side as wide as the
/// selected card's shadow. Of the counts that fit, the most that divides the
/// cards evenly wins, so every row is full and the cards form a rectangle.
pub fn columns(width: u16, count: usize) -> usize {
    let fits = |n: u16| width >= n * MIN_W + (n - 1) * GAP + 2 * SHADOW_W;
    let most = (1..=MAX_COLS.min(count)).rev().find(|&n| fits(n as u16)).unwrap_or(1);
    (2..=most).rev().find(|&n| count.is_multiple_of(n)).unwrap_or(most)
}

/// Where `k` cards go across `width` columns, as (offset, width): together
/// with the gaps they fill it exactly. Spare columns go to mirrored pairs of
/// cards from the outside in, and an odd one to the middle card or the middle
/// gap, so the row is symmetric.
fn row_slots(width: u16, k: usize) -> Vec<(u16, u16)> {
    let n = k as u16;
    let room = width - GAP * (n - 1);
    let (mut widths, mut spare) = (vec![room / n; k], room % n);
    for j in 0..k / 2 {
        if spare < 2 {
            break;
        }
        widths[j] += 1;
        widths[k - 1 - j] += 1;
        spare -= 2;
    }
    let middle_gap = u16::from(spare == 1 && k.is_multiple_of(2));
    if spare == 1 && k % 2 == 1 {
        widths[k / 2] += 1;
    }
    let mut x = 0;
    widths
        .into_iter()
        .enumerate()
        .map(|(j, w)| {
            let slot = (x, w);
            x += w + GAP + if j + 1 == k / 2 { middle_gap } else { 0 };
            slot
        })
        .collect()
}

/// The cards on the selected card's page, at their resting positions.
struct Grid {
    cards: Vec<(usize, Rect)>,
    page: usize,
    pages: usize,
}

/// The cards for `games`, in order. `None` if not even one card fits.
fn layout(area: Rect, games: &[usize], selected: usize) -> Option<Grid> {
    let cols = columns(area.width, games.len());
    let rows = games.len().div_ceil(cols);
    let grid_h = area.height.saturating_sub(DETAILS_H);
    if grid_h < MIN_H + LIFT || area.width < MIN_W + 2 * SHADOW_W {
        return None;
    }
    if games.is_empty() {
        return Some(Grid { cards: Vec::new(), page: 0, pages: 1 });
    }
    let visible = rows.min((grid_h / (MIN_H + LIFT)) as usize);
    // The cards span the width but for a margin each side; the right one
    // takes the selected card's shadow.
    let width = area.width - 2 * SHADOW_W;
    let card_w = (width - GAP * (cols as u16 - 1)) / cols as u16;
    // Keep cards landscape: about 2.5 columns per row, as cells are tall.
    let card_h = (grid_h / visible as u16 - LIFT).min(MAX_H).min(card_w * 2 / 5 + 1).max(MIN_H);
    let pages = rows.div_ceil(visible);
    let at = games.iter().position(|&g| g == selected).unwrap_or(0);
    let page = at / cols / visible;
    let first = page * visible;
    let shown = visible.min(rows - first);
    let total_h = (card_h + LIFT) * shown as u16;
    let x0 = area.x + SHADOW_W;
    let y0 = area.y + (grid_h - total_h) / 2;
    let mut cards = Vec::new();
    for r in 0..shown {
        let start = (first + r) * cols;
        // Only a card count no column count divides leaves a short last
        // row; its cards widen to fill it.
        let row = &games[start..(start + cols).min(games.len())];
        let y = y0 + r as u16 * (card_h + LIFT) + LIFT;
        for (&i, (x, w)) in row.iter().zip(row_slots(width, row.len())) {
            cards.push((i, Rect::new(x0 + x, y, w, card_h)));
        }
    }
    Some(Grid { cards, page, pages })
}

/// Cards for `games`, the ones shown. `anim` is the time in ms since
/// `selected` was chosen. While searching, the search takes the place of the
/// selected game's details.
pub fn render(frame: &mut Frame, area: Rect, games: &[usize], selected: usize, anim: u64, search: Option<&str>) {
    let Some(Grid { cards, page, pages }) = layout(area, games, selected) else {
        return super::too_small(frame, area, (MIN_W + 2 * SHADOW_W, MIN_H + LIFT + DETAILS_H));
    };
    let buf = frame.buffer_mut();
    if let Some(query) = search {
        search_bar(buf, area, query, games.len(), page, pages);
        if games.is_empty() {
            let note = Line::styled(format!("No game matches “{}”", query.trim()), fg(MUTED));
            let y = area.y + area.height.saturating_sub(DETAILS_H) / 2;
            bottom_line(buf, Rect { height: y - area.y + 1, ..area }, note);
        }
    }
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
    if search.is_none() {
        details(buf, area, selected, page, pages);
    }
}

/// The search under the grid, `/query▏`, with how many games match.
fn search_bar(buf: &mut Buffer, area: Rect, query: &str, matches: usize, page: usize, pages: usize) {
    let count = match matches {
        0 => "no match".to_string(),
        n => format!("{n} of {}", GAMES.len()),
    };
    let mut spans = vec![
        Span::styled("/", bold(ACCENT)),
        Span::styled(query.to_string(), bold(TEXT)),
        Span::styled("▏", fg(ACCENT)),
        Span::styled(format!("  ·  {count}"), fg(MUTED)),
    ];
    if pages > 1 {
        spans.push(Span::styled(format!("  ·  page {}/{}", page + 1, pages), fg(MUTED)));
    }
    bottom_line(buf, area, Line::from(spans));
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
    bottom_line(buf, area, line);
}

/// `line` centred on the bottom row of `area`, cut short if too wide.
fn bottom_line(buf: &mut Buffer, area: Rect, line: Line) {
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

    fn all() -> Vec<usize> {
        (0..GAMES.len()).collect()
    }

    fn frame(w: u16, h: u16, selected: usize, anim: u64) -> Buffer {
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| render(f, f.area(), &all(), selected, anim, None)).unwrap();
        t.backend().buffer().clone()
    }

    fn text(buf: &Buffer) -> String {
        buf.content().iter().map(|c| c.symbol()).collect()
    }

    #[test]
    fn only_the_selected_card_moves() {
        for (w, h) in [(78, 22), (118, 38), (60, 30), (40, 40), (198, 58)] {
            for selected in 0..GAMES.len() {
                let cards = layout(Rect::new(0, 0, w, h), &all(), selected).unwrap().cards;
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
        let cards = layout(Rect::new(0, 0, 78, 22), &all(), 0).unwrap().cards;
        let rest = cards[0].1;
        let before = frame(78, 22, 0, 0);
        let after = frame(78, 22, 0, 500);
        assert_eq!(before[(rest.x, rest.y)].symbol(), "╭");
        assert_eq!(after[(rest.x, rest.y - 1)].symbol(), "╭");
    }

    #[test]
    fn every_card_shows_at_80x24_on_its_page() {
        for (i, name) in GAMES.iter().enumerate() {
            let screen = text(&frame(78, 22, i, 500));
            assert!(screen.contains(&format!("▸ {}", name.to_uppercase())), "{name} missing");
        }
    }

    #[test]
    fn short_terminals_page_to_the_selected_card() {
        let Grid { cards, page, pages } = layout(Rect::new(0, 0, 78, 12), &all(), 5).unwrap();
        assert_eq!((page, pages), (2, 8), "two cards a row, one row a page");
        assert!(cards.iter().any(|(i, _)| *i == 5));
    }

    #[test]
    fn columns_follow_width_and_divide_the_games() {
        assert_eq!(columns(30, 8), 1);
        assert_eq!(columns(60, 8), 2);
        assert_eq!(columns(78, 8), 2, "three fit, but would leave the last row short");
        assert_eq!(columns(96, 8), 4);
        assert_eq!(columns(200, 8), 4, "five fit; four divides eight");
        assert_eq!(columns(200, 3), 3, "a search showing three games");
        assert_eq!(columns(200, 1), 1);
    }

    #[test]
    fn rows_split_their_width_symmetrically() {
        for width in 20..120 {
            for k in 1..=5 {
                if width < k as u16 * 3 + GAP * (k as u16 - 1) {
                    continue;
                }
                let slots = row_slots(width, k);
                let (x, w) = slots[k - 1];
                assert_eq!((slots[0].0, x + w), (0, width), "{k} cards fill {width}");
                for j in 0..k {
                    let (a, b) = (slots[j], slots[k - 1 - j]);
                    assert_eq!((a.0, a.1), (width - b.0 - b.1, b.1), "{k} cards in {width} mirror");
                }
            }
        }
    }

    #[test]
    fn cards_form_a_full_width_rectangle() {
        for (w, h) in [(38, 30), (60, 30), (78, 22), (100, 30), (118, 38), (198, 58), (301, 81)] {
            // Every game, and the fewer a search might show.
            for count in 1..=GAMES.len() {
                let games: Vec<usize> = (0..count).collect();
                let cards = layout(Rect::new(0, 0, w, h), &games, 0).unwrap().cards;
                let rows: std::collections::BTreeMap<u16, Vec<Rect>> =
                    cards.iter().fold(Default::default(), |mut m, (_, r)| {
                        m.entry(r.y).or_default().push(*r);
                        m
                    });
                let last = *rows.keys().last().unwrap();
                for (&y, row) in &rows {
                    // Only a count no column count divides, such as all
                    // seven games, leaves a short last row.
                    if y != last || count.is_multiple_of(columns(w, count)) {
                        assert_eq!(row.len(), columns(w, count), "{w}x{h}, {count} games: a full row");
                    }
                    assert_eq!(row[0].x, SHADOW_W, "{w}x{h}, {count} games: starts after the margin");
                    assert_eq!(row.last().unwrap().right(), w - SHADOW_W, "{w}x{h}, {count} games: ends before the margin");
                }
            }
        }
    }

    #[test]
    fn a_search_shows_its_matches_and_count() {
        let mut t = Terminal::new(TestBackend::new(78, 22)).unwrap();
        t.draw(|f| render(f, f.area(), &[3, 7], 3, 500, Some("tet"))).unwrap();
        let screen = text(t.backend().buffer());
        assert!(screen.contains("/tet") && screen.contains("2 of 16"), "the search bar");
        assert!(screen.contains("▸ TETRIS") && screen.contains("SAND TETRIS"));
        assert!(!screen.contains("SNAKE"), "other games are hidden");

        t.draw(|f| render(f, f.area(), &[], 3, 500, Some("zz"))).unwrap();
        let screen = text(t.backend().buffer());
        assert!(screen.contains("No game matches “zz”") && screen.contains("no match"));
    }
}
