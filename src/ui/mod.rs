mod library;
mod game_2048;
mod minesweeper;
mod pong;
mod snake;
mod tetris;
mod tic_tac_toe;
mod welcome;

use crate::app::{ACCENT, App, Screen};
use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    widgets::{Block, Borders, Clear, Paragraph},
};

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();
    if app.screen != Screen::Welcome {
        frame.render_widget(
            Block::default()
                .borders(Borders::ALL)
                .border_type(ratatui::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(ACCENT)),
            area,
        );
    }
    let inner = if app.screen == Screen::Welcome { area } else { Rect {
        x: area.x.saturating_add(1), y: area.y.saturating_add(1),
        width: area.width.saturating_sub(2), height: area.height.saturating_sub(2),
    }};
    match app.screen {
        Screen::Welcome => welcome::render(frame, inner),
        Screen::Library => library::render(frame, inner, app.selected),
        Screen::TicTacToe => tic_tac_toe::render(frame, inner, &app.tic_tac_toe),
        Screen::Tetris => tetris::render(frame, inner, &app.tetris),
        Screen::Pong => pong::render(frame, inner, &app.pong),
        Screen::Snake => snake::render(frame, inner, &app.snake),
        Screen::Game2048 => game_2048::render(frame, inner, &app.game_2048),
        Screen::Minesweeper => minesweeper::render(frame, inner, &app.minesweeper),
    }
    if let Some(msg) = &app.message {
        let w = area.width.min(42);
        let h = 5;
        let r = Rect {
            x: area.x + area.width.saturating_sub(w) / 2,
            y: area.y + area.height.saturating_sub(h) / 2,
            width: w,
            height: h,
        };
        frame.render_widget(Clear, r);
        frame.render_widget(
            Paragraph::new(format!("{msg}\n\nPress any key")).block(
                Block::default()
                    .title(" Notice ")
                    .borders(Borders::ALL)
                    .border_type(ratatui::widgets::BorderType::Rounded)
                    .border_style(Style::default().fg(ACCENT)),
            ),
            r,
        );
    }
}
