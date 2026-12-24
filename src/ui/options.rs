//! The new-game panel, drawn over the library when a game with options is
//! chosen.

use super::{
    library,
    theme::{DIM, FAINT, MUTED, SHADOW, TEXT, bold, caption, center, fg, mix, put},
};
use crate::{app::GAMES, setup};
use ratatui::{
    Frame,
    buffer::Buffer,
    layout::{Rect, Size},
    style::Color,
    text::Line,
    widgets::{Block, BorderType, Clear, Widget},
};

pub const KEYS: &[(&str, &str)] = &[
    ("↑/↓", "option"),
    ("←/→", "change"),
    ("enter", "play"),
    ("esc", "back"),
    ("q", "quit"),
];

const PAD: u16 = 2;

/// Each option is a name over its current choice, `‹ choice ›`, with a
/// blank line between options where there is the height for one. The
/// focused option is lit in the game's colour; one that does not apply is
/// dimmed. The panel is as wide as the longest choice, so it keeps still
/// while the choices cycle.
pub fn render(frame: &mut Frame, area: Rect, game: usize, focus: usize, picks: [usize; 4], term: Size) {
    let rows = setup::rows(game);
    let labels: Vec<Vec<String>> = rows
        .iter()
        .enumerate()
        .map(|(r, row)| (0..row.choices.len()).map(|p| setup::label(game, r, p, term)).collect())
        .collect();
    let widest = labels.iter().flatten().map(|l| l.chars().count()).max().unwrap_or(0) as u16;
    let names = rows.iter().map(|r| r.name.len()).max().unwrap_or(0) as u16;
    let content_w = names.max(widest + 4);
    // One column is kept free for the shadow.
    let w = (content_w + 2 * PAD + 2).min(area.width.saturating_sub(1));
    // Borders and a line of padding above and below, then the options.
    let n = rows.len() as u16;
    let gap = if 3 * n + 3 <= area.height { 3 } else { 2 };
    let h = gap * n + if gap == 3 { 3 } else { 4 };
    let Some(panel) = center(area, w, h).filter(|p| p.width >= 12) else {
        return;
    };
    let color = library::color(game);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(color))
        .title_top(Line::styled(format!(" {} ", GAMES[game].to_uppercase()), bold(color)).centered())
        .title_bottom(caption("enter", "play", color).centered());
    let buf = frame.buffer_mut();
    dim(buf, area);
    library::shadow(buf, area, panel);
    Clear.render(panel, buf);
    let inner = block.inner(panel);
    block.render(panel, buf);
    // Narrow terminals give up padding first, then cut long choices short.
    let pad = PAD.min(inner.width.saturating_sub(content_w) / 2);
    let x = inner.x + pad;
    let slot = inner.width.saturating_sub(2 * pad + 4);
    for (r, row) in rows.iter().enumerate() {
        let y = inner.y + 1 + gap * r as u16;
        let (name, arrow, label) = match (setup::active(game, r, picks), r == focus) {
            (false, _) => (fg(DIM), fg(DIM), fg(DIM)),
            (true, true) => (bold(color), bold(color), bold(TEXT)),
            (true, false) => (fg(MUTED), fg(FAINT), fg(TEXT)),
        };
        put(buf, inner, x, y, row.name, name);
        let text = fit(&labels[r][picks[r]], slot);
        let len = text.chars().count() as u16;
        put(buf, inner, x, y + 1, "‹", arrow);
        put(buf, inner, x + 2 + (slot - len) / 2, y + 1, &text, label);
        put(buf, inner, x + slot + 3, y + 1, "›", arrow);
    }
}

/// Fade what is behind the panel so the panel stands out. Only explicit
/// colours fade; the terminal's own background is left alone.
fn dim(buf: &mut Buffer, area: Rect) {
    let fade = |c: Color| if matches!(c, Color::Rgb(..)) { mix(c, SHADOW, 0.55) } else { c };
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let cell = &mut buf[(x, y)];
            cell.fg = fade(cell.fg);
            cell.bg = fade(cell.bg);
        }
    }
}

/// `s` cut to `width` characters, with an ellipsis if it had to be cut.
fn fit(s: &str, width: u16) -> String {
    let width = width as usize;
    if s.chars().count() <= width {
        s.to_string()
    } else {
        s.chars().take(width.saturating_sub(1)).chain(['…']).collect()
    }
}
