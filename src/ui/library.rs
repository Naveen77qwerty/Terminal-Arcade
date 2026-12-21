use crate::app::{ACCENT, GAMES};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Paragraph},
};
pub fn render(frame: &mut Frame, area: Rect, selected: usize) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(6),
            Constraint::Length(3),
        ])
        .split(area);
    frame.render_widget(
        Paragraph::new("GAME LIBRARY")
            .alignment(Alignment::Center)
            .style(Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)),
        rows[0],
    );
    let grid = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Ratio(1, 2); 2])
        .split(rows[1]);
    for row in 0..2 {
        let cells = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Ratio(1, 3); 3])
            .split(grid[row]);
        for col in 0..3 {
            let i = row * 3 + col;
            let active = i == selected;
            let block = Block::default()
                .title(if active { " ▶ SELECTED " } else { " GAME " })
                .borders(Borders::ALL)
                    .border_type(ratatui::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(if active { ACCENT } else { Color::DarkGray }));
            frame.render_widget(
                Paragraph::new(format!("{}\n\nReady to play", GAMES[i]))
                    .alignment(Alignment::Center)
                    .block(block)
                    .style(Style::default().fg(if active { Color::White } else { Color::Gray })),
                cells[col],
            );
        }
    }
    frame.render_widget(
        Paragraph::new("[Arrows / HJKL] Select   [Enter] Open   [Esc] Home   [Q] Quit")
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::Gray)),
        rows[2],
    );
}
