use crate::{
    app::ACCENT,
    games::minesweeper::{MINES, Minesweeper, SIZE},
};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
};

pub fn render(frame: &mut Frame, area: Rect, game: &Minesweeper) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(SIZE as u16 + 2),
            Constraint::Length(3),
        ])
        .split(area);
    frame.render_widget(
        Paragraph::new(format!(
            "MINESWEEPER  •  MINES {MINES}  •  FLAGS {}",
            game.flags()
        ))
        .alignment(Alignment::Center)
        .style(Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)),
        rows[0],
    );
    let lines: Vec<Line> = (0..SIZE)
        .map(|r| {
            let spans = (0..SIZE).map(|c| {
                let cell = game.board[r][c];
                let (text, color) = if cell.revealed && cell.mine {
                    (" * ".to_string(), Color::Red)
                } else if cell.flagged {
                    (" ⚑ ".to_string(), Color::Yellow)
                } else if !cell.revealed {
                    (" ■ ".to_string(), Color::Gray)
                } else if cell.adjacent == 0 {
                    (" · ".to_string(), Color::DarkGray)
                } else {
                    (format!(" {} ", cell.adjacent), ACCENT)
                };
                let mut style = Style::default().fg(color);
                if game.cursor == (r, c) {
                    style = style.add_modifier(Modifier::REVERSED);
                }
                Span::styled(text, style)
            });
            Line::from(spans.collect::<Vec<_>>())
        })
        .collect();
    frame.render_widget(
        Paragraph::new(lines).alignment(Alignment::Center).block(
            Block::default()
                .title(" Minefield ")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(ACCENT)),
        ),
        rows[1],
    );
    let status = if game.over {
        "BOOM! You hit a mine   [R] Restart   [Esc] Library"
    } else if game.won {
        "You cleared the field!   [R] Restart   [Esc] Library"
    } else {
        "Arrows Move   [Enter] Reveal   [F] Flag   [R] Restart   [Esc] Library"
    };
    frame.render_widget(
        Paragraph::new(status)
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::Gray)),
        rows[2],
    );
}
