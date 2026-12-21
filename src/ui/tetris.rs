use crate::{
    app::ACCENT,
    games::tetris::{HEIGHT, Tetris, WIDTH},
};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};
pub fn render(frame: &mut Frame, area: Rect, game: &Tetris) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(3),
        ])
        .split(area);
    frame.render_widget(
        Paragraph::new("TETRIS")
            .alignment(Alignment::Center)
            .style(Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)),
        rows[0],
    );
    let panels = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(22), Constraint::Length(28)])
        .split(rows[1]);
    let falling = game.cells_now();
    let lines = (0..HEIGHT)
        .map(|y| {
            let mut spans = vec![Span::raw(" ")];
            for x in 0..WIDTH {
                let active = !game.over && falling.contains(&(x as i32, y as i32));
                let filled = game.board[y][x] || active;
                spans.push(Span::styled(
                    if filled { "██" } else { "  " },
                    Style::default().fg(if active { ACCENT } else { Color::Blue }),
                ));
            }
            Line::from(spans)
        })
        .collect::<Vec<_>>();
    frame.render_widget(
        Paragraph::new(lines).block(
            Block::default()
                .title(format!(" Board • Score: {} ", game.score))
                .borders(Borders::ALL)
                    .border_type(ratatui::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(ACCENT)),
        ),
        panels[0],
    );
    let controls = if game.over {
        "GAME OVER\n\n[R] Restart\n[Esc] Library"
    } else {
        "← → Move\n↑ / Space Rotate\n↓ Soft drop\n[R] Restart\n[Esc] Library"
    };
    frame.render_widget(
        Paragraph::new(controls)
            .block(Block::default().title(" Controls ").borders(Borders::ALL).border_type(ratatui::widgets::BorderType::Rounded))
            .style(Style::default().fg(Color::Gray)),
        panels[1],
    );
    frame.render_widget(
        Paragraph::new(if game.over {
            "Game over"
        } else {
            "Piece falls automatically"
        })
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::Gray)),
        rows[2],
    );
}
