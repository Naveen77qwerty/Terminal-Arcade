use super::theme::{ACCENT, FAINT, MUTED, bold, fg, hints, mix, pulse, put};
use crate::app::GAMES;
use ratatui::{
    Frame,
    layout::Rect,
    style::Color,
    text::{Line, Span},
};

const LOGO: [&str; 5] = [
    "▀█▀ █▀▀ █▀█ █▀▄▀█ █ █▄ █ ▄▀█ █  ",
    " █  ██▄ █▀▄ █ ▀ █ █ █ ▀█ █▀█ █▄▄",
    "",
    "▀▄  ▄▀█ █▀█ █▀▀ ▄▀█ █▀▄ █▀▀",
    "▄▀  █▀█ █▀▄ █▄▄ █▀█ █▄▀ ██▄",
];
const LOGO_W: u16 = 32;
const SHINE: Color = Color::Rgb(215, 255, 242);

/// Mirrors the project banner: corner brackets, the block-letter logo with a
/// highlight that sweeps across it now and then, and a pulsing prompt.
pub fn render(frame: &mut Frame, area: Rect, ms: u64) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    let buf = frame.buffer_mut();
    let keys = hints(&[("enter", "start"), ("q", "quit")], area.width as usize);
    let kx = area.x + area.width.saturating_sub(keys.width() as u16) / 2;
    buf.set_line(kx, area.bottom().saturating_sub(1), &keys, area.width);
    let stage = Rect { height: area.height.saturating_sub(1), ..area };
    if stage.width >= 24 && stage.height >= 8 {
        brackets(buf, stage);
    }

    let big = stage.width >= LOGO_W + 8 && stage.height >= 18;
    let tagline = if stage.width >= 66 {
        "P L A Y   T E R M I N A L - S T Y L E   M I N I   G A M E S"
    } else {
        "PLAY TERMINAL-STYLE MINI GAMES"
    };
    let roster = GAMES.map(str::to_uppercase).join(" · ");
    let prompt_color = mix(MUTED, ACCENT, pulse(ms, 1800));

    let mut lines: Vec<Line> = Vec::new();
    if big {
        // Sweep a highlight band across the logo every 5 s.
        let band = (ms % 5000) as f32 / 22.0 - 8.0;
        for row in LOGO {
            let spans = row.chars().enumerate().map(|(x, ch)| {
                let glow = (1.0 - (x as f32 - band).abs() / 4.0).max(0.0);
                Span::styled(ch.to_string(), fg(mix(ACCENT, SHINE, glow)))
            });
            lines.push(Line::from(spans.collect::<Vec<_>>()));
        }
    } else {
        lines.push(Line::from(vec![
            Span::styled("TERMINAL ", bold(ACCENT)),
            Span::styled("› ARCADE", bold(ACCENT)),
        ]));
    }
    lines.push(Line::default());
    if big {
        lines.push(Line::default());
    }
    lines.push(Line::from(Span::styled(tagline, fg(MUTED))));
    lines.push(Line::default());
    lines.push(Line::default());
    lines.push(Line::from(Span::styled("▶  PRESS ENTER TO START", bold(prompt_color))));
    if stage.height >= 14 && stage.width as usize >= roster.chars().count() + 4 {
        lines.push(Line::default());
        lines.push(Line::default());
        lines.push(Line::from(Span::styled(roster, fg(FAINT))));
    }

    let top = stage.y + stage.height.saturating_sub(lines.len() as u16) / 2;
    for (i, line) in lines.iter().enumerate() {
        let y = top + i as u16;
        if y >= stage.bottom() {
            break;
        }
        // Logo rows share a left edge, so the `›` lines up under the `T`.
        let w = if big && i < LOGO.len() { LOGO_W } else { line.width() as u16 };
        let x = stage.x + stage.width.saturating_sub(w) / 2;
        buf.set_line(x, y, line, stage.right().saturating_sub(x));
    }
}

/// Heavy corner brackets with faint rules between them, like the banner art.
fn brackets(buf: &mut ratatui::buffer::Buffer, r: Rect) {
    let (l, rt, top, bot) = (r.x + 1, r.right() - 2, r.y, r.bottom() - 1);
    let arm = fg(ACCENT);
    let rule = fg(FAINT);
    for x in l + 4..rt.saturating_sub(3) {
        put(buf, r, x, top, "─", rule);
        put(buf, r, x, bot, "─", rule);
    }
    put(buf, r, l, top, "┏━━━", arm);
    put(buf, r, rt - 3, top, "━━━┓", arm);
    put(buf, r, l, bot, "┗━━━", arm);
    put(buf, r, rt - 3, bot, "━━━┛", arm);
    put(buf, r, l, top + 1, "┃", arm);
    put(buf, r, rt, top + 1, "┃", arm);
    put(buf, r, l, bot - 1, "┃", arm);
    put(buf, r, rt, bot - 1, "┃", arm);
}
