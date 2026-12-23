mod game_2048;
mod library;
mod minesweeper;
mod pong;
mod snake;
mod tetris;
mod theme;
mod tic_tac_toe;
mod welcome;

use crate::app::{App, Screen};
use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Paragraph},
};
use theme::{ACCENT, MUTED, TEXT, bold, fg, hints};

/// Key hints for the library until it gets its own.
const HOME: &[(&str, &str)] = &[("esc", "home"), ("q", "quit")];
/// Key hints for games that still draw their own controls footer.
const BACK: &[(&str, &str)] = &[("esc", "library"), ("q", "quit")];

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();
    if app.screen == Screen::Welcome {
        welcome::render(frame, area);
    } else {
        let (name, status, keys) = match app.screen {
            Screen::Library => ("LIBRARY", Line::default(), HOME),
            Screen::Snake => ("SNAKE", Line::default(), BACK),
            Screen::TicTacToe => ("TIC-TAC-TOE", Line::default(), BACK),
            Screen::Pong => ("PONG", Line::default(), BACK),
            Screen::Tetris => ("TETRIS", Line::default(), BACK),
            Screen::Game2048 => ("2048", Line::default(), BACK),
            Screen::Minesweeper => ("MINESWEEPER", Line::default(), BACK),
            Screen::Welcome => unreachable!(),
        };
        let inner = chrome(frame, area, name, status, keys);
        match app.screen {
            Screen::Library => library::render(frame, inner, app.selected),
            Screen::Snake => snake::render(frame, inner, &app.snake),
            Screen::TicTacToe => tic_tac_toe::render(frame, inner, &app.tic_tac_toe),
            Screen::Pong => pong::render(frame, inner, &app.pong),
            Screen::Tetris => tetris::render(frame, inner, &app.tetris),
            Screen::Game2048 => game_2048::render(frame, inner, &app.game_2048),
            Screen::Minesweeper => minesweeper::render(frame, inner, &app.minesweeper),
            Screen::Welcome => {}
        }
    }
    if let Some(msg) = &app.message {
        let w = area.width.min(42);
        let h = 5.min(area.height);
        let r = Rect {
            x: area.x + area.width.saturating_sub(w) / 2,
            y: area.y + area.height.saturating_sub(h) / 2,
            width: w,
            height: h,
        };
        frame.render_widget(Clear, r);
        frame.render_widget(
            Paragraph::new(format!("{msg}\n\nPress any key")).block(
                Block::bordered()
                    .title(" Notice ")
                    .border_type(BorderType::Rounded)
                    .border_style(fg(ACCENT)),
            ),
            r,
        );
    }
}

/// The shared frame: app and screen name top-left, stats top-right, key hints
/// along the bottom edge (btop-style). Returns the area inside it.
fn chrome(frame: &mut Frame, area: Rect, name: &str, status: Line<'static>, keys: &[(&str, &str)]) -> Rect {
    let mut title = vec![Span::raw(" ")];
    if area.width >= 56 {
        title.push(Span::styled("TERMINAL ARCADE", bold(ACCENT)));
        title.push(Span::styled(" › ", fg(MUTED)));
    }
    title.push(Span::styled(name.to_string(), bold(TEXT)));
    title.push(Span::raw(" "));
    let title = Line::from(title);
    let fits_status = title.width() + status.width() + 4 <= area.width as usize;
    let mut block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(ACCENT))
        .title_top(title)
        .title_bottom(hints(keys, area.width.saturating_sub(4) as usize).centered());
    if fits_status {
        block = block.title_top(status.right_aligned());
    }
    let inner = block.inner(area);
    frame.render_widget(block, area);
    inner
}
