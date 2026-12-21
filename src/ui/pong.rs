use crate::{
    app::ACCENT,
    games::pong::{Pong, Result},
};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Borders, Paragraph},
};

pub fn render(frame: &mut Frame, area: Rect, game: &Pong) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(3),
        ])
        .split(area);
    frame.render_widget(
        Paragraph::new(format!(
            "PONG     {}  :  {}",
            game.left_score, game.right_score
        ))
        .alignment(Alignment::Center)
        .style(Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)),
        rows[0],
    );
    let play = rows[1];
    frame.render_widget(
        Block::default()
            .borders(Borders::ALL)
                    .border_type(ratatui::widgets::BorderType::Rounded)
            .border_style(Style::default().fg(Color::DarkGray)),
        play,
    );
    let w = play.width.saturating_sub(2) as f32;
    let h = play.height.saturating_sub(2) as f32;
    let left_x = play.x + 2;
    let right_x = play.x + play.width.saturating_sub(3);
    let paddle_height = (4.0 / 24.0 * h).max(2.0) as u16;
    for (x, y) in [(left_x, game.left_y), (right_x, game.right_y)] {
        let center = (y / 24.0 * h) as u16;
        let top = center.saturating_sub(paddle_height / 2);
        let bottom = (center + paddle_height / 2).min(h as u16);
        for row in top..bottom {
            frame.render_widget(
                Paragraph::new("█").style(Style::default().fg(ACCENT)),
                Rect::new(x, play.y + 1 + row, 1, 1),
            );
        }
    }
    let bx = play.x + 2 + (game.ball_x / 80.0 * w) as u16;
    let by = play.y + 1 + (game.ball_y / 24.0 * h) as u16;
    frame.render_widget(
        Paragraph::new("●").style(Style::default().fg(Color::Yellow)),
        Rect::new(
            bx.min(play.x + play.width.saturating_sub(2)),
            by.min(play.y + play.height.saturating_sub(2)),
            1,
            1,
        ),
    );
    let status = match game.result {
        Result::Playing if game.paused => "PAUSED  [Space] Resume",
        Result::Playing => {
            "W/S Left paddle   ↑/↓ Right paddle   [Space] Pause   [R] Restart   [Esc] Back"
        }
        Result::LeftWon => "Left player wins!  [R] Rematch   [Esc] Back",
        Result::RightWon => "Right player wins!  [R] Rematch   [Esc] Back",
    };
    frame.render_widget(
        Paragraph::new(Line::from(status))
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::Gray)),
        rows[2],
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn renders_inside_a_wide_terminal() {
        let mut terminal = Terminal::new(TestBackend::new(97, 48)).unwrap();
        terminal
            .draw(|frame| {
                let area = Rect::new(1, 1, 95, 46);
                render(frame, area, &Pong::default());
            })
            .unwrap();
    }
}
