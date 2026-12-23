//! Shared palette, colour easing and small drawing helpers.
use ratatui::{
    buffer::Buffer,
    layout::{Position, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
};

pub const ACCENT: Color = Color::Rgb(80, 220, 180);
pub const TEXT: Color = Color::Rgb(226, 228, 240);
pub const MUTED: Color = Color::Rgb(124, 126, 150);
pub const FAINT: Color = Color::Rgb(66, 68, 88);
/// What idle artwork fades toward.
pub const DIM: Color = Color::Rgb(46, 48, 62);
pub const SHADOW: Color = Color::Rgb(10, 10, 16);
pub const INK: Color = Color::Rgb(24, 25, 34);
pub const CORAL: Color = Color::Rgb(255, 120, 120);
pub const GOLD: Color = Color::Rgb(250, 205, 90);
pub const WHITE: Color = Color::Rgb(245, 246, 252);

/// Blend from `a` (t = 0) to `b` (t = 1). Non-RGB colours snap at the midpoint.
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    match (a, b) {
        (Color::Rgb(r1, g1, b1), Color::Rgb(r2, g2, b2)) => {
            let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
            Color::Rgb(l(r1, r2), l(g1, g2), l(b1, b2))
        }
        _ if t < 0.5 => a,
        _ => b,
    }
}

/// Cubic ease-out: quick start, soft landing.
pub fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// 0..1..0 once per `period_ms`, for pulsing things.
pub fn pulse(ms: u64, period_ms: u64) -> f32 {
    let phase = (ms % period_ms) as f32 / period_ms as f32;
    0.5 - 0.5 * (phase * std::f32::consts::TAU).cos()
}

pub fn fg(c: Color) -> Style {
    Style::new().fg(c)
}

pub fn bold(c: Color) -> Style {
    Style::new().fg(c).add_modifier(Modifier::BOLD)
}

/// Key hints as `key label · key label`, keeping as many as fit in `max` columns.
pub fn hints(items: &[(&str, &str)], max: usize) -> Line<'static> {
    let mut spans = vec![Span::raw(" ")];
    let mut used = 2;
    for (i, (key, label)) in items.iter().enumerate() {
        let sep = if i == 0 { 0 } else { 3 };
        let need = sep + key.chars().count() + 1 + label.chars().count();
        if used + need > max {
            break;
        }
        if i > 0 {
            spans.push(Span::styled(" · ", fg(FAINT)));
        }
        spans.push(Span::styled(key.to_string(), bold(ACCENT)));
        spans.push(Span::styled(format!(" {label}"), fg(MUTED)));
        used += need;
    }
    spans.push(Span::raw(" "));
    Line::from(spans)
}

/// `LABEL value · LABEL value`, for the stats set into a frame's top edge.
pub fn stats(items: &[(&str, String)]) -> Line<'static> {
    let mut spans = vec![Span::raw(" ")];
    for (i, (label, value)) in items.iter().enumerate() {
        if i > 0 {
            spans.push(Span::styled(" · ", fg(FAINT)));
        }
        spans.push(Span::styled(format!("{label} "), fg(MUTED)));
        spans.push(Span::styled(value.clone(), bold(TEXT)));
    }
    spans.push(Span::raw(" "));
    Line::from(spans)
}

/// A short state message (`PAUSED · space resume`) for a board's bottom edge.
pub fn caption(title: &str, action: &str, color: Color) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!(" {title} "), bold(color)),
        Span::styled(format!("· {action} "), fg(MUTED)),
    ])
}

/// Write `s` at (x, y), clipped to `clip`; never panics outside the buffer.
pub fn put(buf: &mut Buffer, clip: Rect, x: u16, y: u16, s: &str, style: Style) {
    let clip = clip.intersection(buf.area);
    if clip.contains(Position { x, y }) {
        buf.set_stringn(x, y, s, (clip.right() - x) as usize, style);
    }
}

/// Fill `area` with spaces on a background colour.
pub fn fill(buf: &mut Buffer, area: Rect, bg: Color) {
    let area = area.intersection(buf.area);
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            buf[(x, y)].set_char(' ').set_bg(bg);
        }
    }
}

/// Centre a `w`×`h` box inside `area`, or `None` if it does not fit.
pub fn center(area: Rect, w: u16, h: u16) -> Option<Rect> {
    (w <= area.width && h <= area.height).then(|| Rect {
        x: area.x + (area.width - w) / 2,
        y: area.y + (area.height - h) / 2,
        width: w,
        height: h,
    })
}
