//! The Chicken Hope lane-crossing screen.

use super::{pixels::Canvas, theme::{ACCENT, GOLD, MUTED, TEXT, stats}};
use crate::games::chicken_hope::{ChickenHope, HEIGHT, WIDTH};
use ratatui::{Frame, layout::Rect, style::Color, text::{Line, Span}, widgets::Paragraph};

pub const KEYS: &[(&str, &str)] = &[
    ("↑←↓→ / WASD", "hop"), ("p", "pause"), ("r", "restart"), ("esc", "library"), ("q", "quit"),
];

const GRASS: Color = Color::Rgb(32, 76, 62);
const GRASS_DARK: Color = Color::Rgb(24, 59, 51);
const ROAD: Color = Color::Rgb(42, 46, 58);
const ROAD_EDGE: Color = Color::Rgb(255, 207, 105);
const CAR_COLORS: [Color; 4] = [
    Color::Rgb(255, 102, 114), Color::Rgb(255, 177, 76),
    Color::Rgb(89, 190, 255), Color::Rgb(176, 126, 255),
];
const CHICKEN: Color = Color::Rgb(255, 244, 190);

pub fn status(game: &ChickenHope) -> Line<'static> {
    stats(&[
        ("CROSSED", game.score.to_string()),
        ("BEST", game.best.to_string()),
        ("LIVES", "♥ ".repeat(game.lives as usize)),
    ])
}

pub fn render(frame: &mut Frame, area: Rect, game: &ChickenHope, ms: u64) {
    if area.width < 70 || area.height < 18 {
        frame.render_widget(Paragraph::new("Chicken Hope needs an 80×24 terminal").style(ratatui::style::Style::default().fg(MUTED)), area);
        return;
    }
    let mut canvas = Canvas::new(area);
    let (cw, ch) = (4_i32.min(canvas.w / WIDTH), 3_i32.min(canvas.h / HEIGHT));
    if cw < 2 || ch < 2 { return; }
    let (gw, gh) = (WIDTH * cw, HEIGHT * ch);
    let (ox, oy) = ((canvas.w - gw) / 2, (canvas.h - gh) / 2);

    for row in 0..HEIGHT {
        let y = oy + row * ch;
        let safe = row % 2 == 0;
        let base = if safe { GRASS } else { ROAD };
        canvas.rect(ox, y, gw, ch, base);
        if safe {
            for col in 0..WIDTH {
                let x = ox + col * cw;
                let patch = (col + row * 3) % 4 == 0;
                if patch { canvas.rect(x + cw / 2, y + ch / 2, 1, 1, GRASS_DARK); }
            }
        } else {
            canvas.rect(ox, y, gw, 1, ROAD_EDGE);
            if row < HEIGHT - 1 { canvas.rect(ox, y + ch - 1, gw, 1, ROAD_EDGE); }
            for col in (1..WIDTH).step_by(3) {
                canvas.rect(ox + col * cw, y + ch / 2, cw / 2, 1, Color::Rgb(111, 112, 122));
            }
        }
    }
    // The destination bank gets a small sun badge; the home bank has a nest.
    for dx in -1..=1 { canvas.rect(ox + gw / 2 + dx, oy + 1, 1, 1, GOLD); }
    let home_y = oy + (HEIGHT - 1) * ch;
    canvas.rect(ox + gw / 2 - 2, home_y + ch - 1, 5, 1, Color::Rgb(148, 99, 55));

    for lane in &game.lanes {
        let y = oy + lane.row * ch;
        for car in &lane.cars {
            let x = ox + (car.x * cw as f32).round() as i32;
            let w = (car.width * cw as f32).round() as i32;
            let color = CAR_COLORS[car.color % CAR_COLORS.len()];
            canvas.rect(x, y + 1, w, (ch - 2).max(1), color);
            if w >= 7 && ch >= 3 {
                canvas.rect(x + 2, y + 1, w - 4, 1, Color::Rgb(165, 225, 234));
            }
            canvas.rect(x + 1, y + ch - 1, 1, 1, Color::Rgb(255, 235, 170));
            canvas.rect(x + w - 2, y + ch - 1, 1, 1, Color::Rgb(255, 235, 170));
        }
    }
    if game.invulnerable <= 0.0 || (ms / 90).is_multiple_of(2) {
        let x = ox + game.x * cw;
        let y = oy + game.y * ch;
        let cx = x + cw / 2;
        canvas.rect(cx - 1, y, 3, 1, Color::Rgb(235, 83, 81));
        canvas.rect(cx - 1, y + 1, 3, 1, CHICKEN);
        canvas.rect(cx, y + 2, 2, 1, Color::Rgb(245, 174, 69));
        canvas.rect(cx + 1, y + 1, 1, 1, Color::Rgb(45, 48, 60));
    }
    canvas.draw(frame.buffer_mut(), area);

    if game.paused || game.over {
        let label = if game.over { " GAME OVER · R TO RETRY " } else { " PAUSED · P TO RESUME " };
        let style = ratatui::style::Style::default().fg(if game.over { GOLD } else { ACCENT }).bg(Color::Rgb(22, 25, 37));
        let line = Line::from(Span::styled(label, style)).centered();
        let y = area.y + area.height / 2;
        frame.render_widget(Paragraph::new(line), Rect::new(area.x, y, area.width, 1));
    } else if game.invulnerable > 0.0 {
        let line = Line::from(Span::styled(" ✦ NICE SAVE! ✦ ", ratatui::style::Style::default().fg(TEXT).bg(Color::Rgb(32, 76, 62)))).centered();
        frame.render_widget(Paragraph::new(line), Rect::new(area.x, area.y + 1, area.width, 1));
    }
}
