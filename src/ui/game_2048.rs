use crate::{app::ACCENT, games::game_2048::Game2048};
use ratatui::{Frame, layout::{Alignment, Constraint, Direction, Layout}, style::{Color, Modifier, Style}, widgets::{Block, Borders, Paragraph}};

pub fn render(frame: &mut Frame, area: ratatui::layout::Rect, game: &Game2048) {
    let rows=Layout::default().direction(Direction::Vertical).constraints([Constraint::Length(3),Constraint::Min(10),Constraint::Length(3)]).split(area);
    frame.render_widget(Paragraph::new("2048").alignment(Alignment::Center).style(Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)),rows[0]);
    let mut lines=Vec::new();
    for row in game.board { lines.push(row.iter().map(|v| if *v==0 {"    ".to_string()} else {format!("{:4}",v)}).collect::<Vec<_>>().join(" │ ")); }
    frame.render_widget(Paragraph::new(lines.join("\n─────────────\n")).alignment(Alignment::Center).block(Block::default().title(" Tiles ").borders(Borders::ALL).border_type(ratatui::widgets::BorderType::Rounded).border_style(Style::default().fg(ACCENT))).style(Style::default().fg(Color::Yellow)),rows[1]);
    let status=if game.won {"2048 reached! Keep playing   [R] Restart   [Esc] Library"} else if game.over {"No moves left   [R] Restart   [Esc] Library"} else {"Arrow keys move   [R] Restart   [Esc] Library"};
    frame.render_widget(Paragraph::new(status).alignment(Alignment::Center).style(Style::default().fg(Color::Gray)),rows[2]);
}
