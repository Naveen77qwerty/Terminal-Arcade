use super::{
    pixels::{Canvas, number_width},
    theme::{ACCENT, CORAL, bold, caption, center, fill, put, stats},
};
use crate::games::game_2048::Game2048;
use ratatui::{Frame, layout::Rect, style::Color, text::Line};

pub const KEYS: &[(&str, &str)] = &[("←↑↓→", "slide"), ("r", "restart"), ("esc", "library"), ("q", "quit")];

pub const SLOT: Color = Color::Rgb(44, 47, 62);
const EDGE: Color = Color::Rgb(150, 120, 100);
/// Tile width, tile height, column gap, row gap — largest first.
const SIZES: [(u16, u16, u16, u16); 6] =
    [(18, 7, 2, 1), (12, 5, 2, 1), (9, 3, 1, 1), (7, 3, 1, 1), (6, 1, 1, 1), (5, 1, 1, 0)];

/// Background and number colour for a tile: cool slate for small values,
/// warming through orange and gold, and the arcade's mint at 2048.
pub fn tile_colors(v: u32) -> (Color, Color) {
    let dark = Color::Rgb(30, 28, 36);
    let light = Color::Rgb(240, 238, 248);
    match v {
        2 => (Color::Rgb(92, 88, 116), light),
        4 => (Color::Rgb(122, 108, 146), light),
        8 => (Color::Rgb(236, 150, 84), dark),
        16 => (Color::Rgb(240, 122, 74), dark),
        32 => (Color::Rgb(240, 96, 84), dark),
        64 => (Color::Rgb(232, 72, 96), light),
        128 => (Color::Rgb(250, 212, 96), dark),
        256 => (Color::Rgb(250, 200, 72), dark),
        512 => (Color::Rgb(248, 186, 56), dark),
        1024 => (Color::Rgb(246, 172, 44), dark),
        2048 => (ACCENT, dark),
        _ => (Color::Rgb(180, 120, 255), dark),
    }
}

pub fn status(g: &Game2048) -> Line<'static> {
    let best = g.board.iter().flatten().max().copied().unwrap_or(0);
    stats(&[("BEST TILE", best.to_string())])
}

/// Tiles take the largest size that fits; at the largest, numbers are drawn in
/// big block digits.
pub fn render(frame: &mut Frame, area: Rect, g: &Game2048) {
    let found = SIZES.iter().find_map(|&(tw, th, gx, gy)| {
        center(area, 4 * tw + 5 * gx + 2, 4 * th + 5 * gy + 2).map(|r| (r, tw, th, gx, gy))
    });
    let Some((board, tw, th, gx, gy)) = found else {
        return super::too_small(frame, area, (27, 6));
    };
    let caption = if g.over {
        Some(caption("NO MOVES LEFT", "r restart", CORAL))
    } else if g.won {
        Some(caption("2048 REACHED", "keep going", ACCENT))
    } else {
        None
    };
    let block = super::board_block(EDGE, caption);
    let inner = block.inner(board);
    frame.render_widget(block, board);
    let buf = frame.buffer_mut();
    for (r, row) in g.board.iter().enumerate() {
        for (c, &v) in row.iter().enumerate() {
            let rect = Rect::new(
                inner.x + gx + c as u16 * (tw + gx),
                inner.y + gy + r as u16 * (th + gy),
                tw,
                th,
            );
            if v == 0 {
                fill(buf, rect, SLOT);
                continue;
            }
            let (bg, fg) = tile_colors(v);
            if th >= 7 && number_width(v, 1) + 2 <= tw as i32 {
                let mut cv = Canvas::new(rect);
                cv.rect(0, 0, cv.w, cv.h, bg);
                cv.number((cv.w - number_width(v, 1)) / 2, (cv.h - 5) / 2, v, 1, fg);
                cv.draw(buf, rect);
            } else {
                fill(buf, rect, bg);
                let s = v.to_string();
                let x = rect.x + tw.saturating_sub(s.len() as u16) / 2;
                put(buf, rect, x, rect.y + (th - 1) / 2, &s, bold(fg).bg(bg));
            }
        }
    }
}
