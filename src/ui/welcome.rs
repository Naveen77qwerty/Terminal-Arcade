use crate::app::ACCENT;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Paragraph, Wrap},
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
        Paragraph::new("<- FAST PLAY ->")
            .style(Style::default().fg(ACCENT).add_modifier(Modifier::BOLD))
            .alignment(Alignment::Center),
        rows[0],
    );
    let mut body = vec![
        Line::from(Span::styled("▀█▀ █▀▀ █▀█ █▀▄▀█ █ █▄ █ ▄▀█ █  ", Style::default().fg(ACCENT))),
        Line::from(Span::styled(" █  ██▄ █▀▄ █ ▀ █ █ █ ▀█ █▀█ █▄▄", Style::default().fg(ACCENT))),
        Line::from(""),
        Line::from(Span::styled("▀▄  ▄▀█ █▀█ █▀▀ ▄▀█ █▀▄ █▀▀", Style::default().fg(ACCENT))),
        Line::from(Span::styled("▄▀  █▀█ █▀▄ █▄▄ █▀█ █▄▀ ██▄", Style::default().fg(ACCENT))),
        Line::from(""),
        Line::from(Span::styled(
            "A little arcade, right in your terminal.",
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from("Choose a game, learn its controls, and play around."),
        Line::from(""),
        Line::from(Span::styled(
            "Press ENTER to browse games",
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        )),
    ];
    let vertical_padding = rows[1].height.saturating_sub(body.len() as u16 + 2) / 2;
    for _ in 0..vertical_padding {
        body.insert(0, Line::from(""));
    }
    frame.render_widget(
        Paragraph::new(body)
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: false }),
        rows[1],
    );
    frame.render_widget(
        Paragraph::new("[Enter] Browse   [Q] Quit")
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::Gray)),
        rows[2],
    );
}
