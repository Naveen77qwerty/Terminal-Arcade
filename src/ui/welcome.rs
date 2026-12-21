use crate::app::ACCENT;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
};
pub fn render(frame: &mut Frame, area: Rect) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(3),
        ])
        .split(area);
    frame.render_widget(
        Paragraph::new("TERMINAL ARCADE  •  RUST / RATATUI")
            .style(Style::default().fg(ACCENT).add_modifier(Modifier::BOLD))
            .alignment(Alignment::Center),
        rows[0],
    );
    let body = vec![
        Line::from(""),
        Line::from(Span::styled(
            "A little arcade, right in your terminal.",
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from("Choose a game, learn its controls, and play a round."),
        Line::from("Each game will have a layout built for the way it plays."),
        Line::from(""),
        Line::from(Span::styled(
            "Press ENTER to browse games",
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        )),
    ];
    frame.render_widget(
        Paragraph::new(body)
            .block(
                Block::default()
                    .title(" Welcome ")
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::DarkGray)),
            )
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true }),
        rows[1],
    );
    frame.render_widget(
        Paragraph::new("[Enter] Browse   [Q] Quit")
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::Gray)),
        rows[2],
    );
}
