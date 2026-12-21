use crate::{app::ACCENT, games::tic_tac_toe::TicTacToe};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Paragraph},
};
pub fn render(frame: &mut Frame, area: Rect, game: &TicTacToe) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(9),
            Constraint::Length(3),
        ])
        .split(area);
    frame.render_widget(
        Paragraph::new("TIC-TAC-TOE")
            .alignment(Alignment::Center)
            .style(Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)),
        rows[0],
    );
    let rs = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Ratio(1, 3); 3])
        .split(rows[1]);
    for r in 0..3 {
        let cs = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Ratio(1, 3); 3])
            .split(rs[r]);
        for c in 0..3 {
            let i = r * 3 + c;
            let val = if game.board[i] == ' ' {
                (i + 1).to_string()
            } else {
                game.board[i].to_string()
            };
            let color = match game.board[i] {
                'X' => ACCENT,
                'O' => Color::LightRed,
                _ => Color::Gray,
            };
            frame.render_widget(
                Paragraph::new(val)
                    .alignment(Alignment::Center)
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                    .border_type(ratatui::widgets::BorderType::Rounded)
                            .border_style(Style::default().fg(Color::DarkGray)),
                    )
                    .style(Style::default().fg(color).add_modifier(Modifier::BOLD)),
                cs[c],
            );
        }
    }
    let status = match game.outcome {
        Some('D') => "Draw! [R] Replay [Esc] Library".into(),
        Some(w) => format!("{w} wins! [R] Replay [Esc] Library"),
        _ => format!("{}'s turn — press 1–9 [R] Restart [Esc] Library", game.turn),
    };
    frame.render_widget(
        Paragraph::new(status)
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::Gray)),
        rows[2],
    );
}
