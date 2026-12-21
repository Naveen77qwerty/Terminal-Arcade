use crate::{app::ACCENT, games::snake::{Snake, WIDTH, HEIGHT}};
use ratatui::{Frame, layout::{Alignment, Constraint, Direction, Layout}, style::{Color, Modifier, Style}, widgets::{Block, Borders, Paragraph}};

pub fn render(frame: &mut Frame, area: ratatui::layout::Rect, game: &Snake) {
    let rows = Layout::default().direction(Direction::Vertical).constraints([Constraint::Length(3), Constraint::Min(10), Constraint::Length(3)]).split(area);
    frame.render_widget(Paragraph::new(format!("SNAKE  •  SCORE {}", game.score)).alignment(Alignment::Center).style(Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)), rows[0]);
    let mut lines = Vec::new();
    for y in 0..HEIGHT { let mut line = String::new(); for x in 0..WIDTH { line.push_str(if game.body.front() == Some(&(x,y)) { "@ " } else if game.body.contains(&(x,y)) { "▓ " } else if game.food == (x,y) { "● " } else { "  " }); } lines.push(line); }
    frame.render_widget(Paragraph::new(lines.join("\n")).block(Block::default().title(" Playfield ").borders(Borders::ALL).border_type(ratatui::widgets::BorderType::Rounded).border_style(Style::default().fg(ACCENT))).style(Style::default().fg(Color::Green)), rows[1]);
    let status = if game.over { "GAME OVER  [R] Restart  [Esc] Library" } else if game.paused { "PAUSED  [Space] Resume" } else { "Arrows / WASD Move   [Space] Pause   [R] Restart   [Esc] Library" };
    frame.render_widget(Paragraph::new(status).alignment(Alignment::Center).style(Style::default().fg(Color::Gray)), rows[2]);
}
