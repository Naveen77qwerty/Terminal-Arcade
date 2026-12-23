mod cards;
mod game_2048;
mod library;
mod minesweeper;
mod pixels;
mod pong;
mod snake;
mod tetris;
mod theme;
mod tic_tac_toe;
mod welcome;

use crate::app::{App, Screen};
use ratatui::{
    Frame,
    layout::{Alignment, Rect, Size},
    style::Color,
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Paragraph, Wrap},
};
use theme::{ACCENT, GOLD, MUTED, TEXT, bold, fg, hints};

/// How many columns the library grid uses in a terminal of this size. Input
/// reads it so the arrow keys follow what is on screen.
pub fn library_columns(size: Size) -> usize {
    library::columns(size.width.saturating_sub(2))
}

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let clock = app.started.elapsed().as_millis() as u64;
    if app.screen == Screen::Welcome {
        welcome::render(frame, area, clock);
    } else {
        let (name, status, keys) = match app.screen {
            Screen::Library => ("LIBRARY", library::status(), library::KEYS),
            Screen::Snake => ("SNAKE", snake::status(&app.snake), snake::KEYS),
            Screen::TicTacToe => ("TIC-TAC-TOE", tic_tac_toe::status(&app.tic_tac_toe), tic_tac_toe::KEYS),
            Screen::Pong => ("PONG", pong::status(&app.pong), pong::KEYS),
            Screen::Tetris => ("TETRIS", tetris::status(&app.tetris), tetris::KEYS),
            Screen::Game2048 => ("2048", game_2048::status(&app.game_2048), game_2048::KEYS),
            Screen::Minesweeper => ("MINESWEEPER", minesweeper::status(&app.minesweeper), minesweeper::KEYS),
            Screen::Welcome => unreachable!(),
        };
        let inner = chrome(frame, area, name, status, keys);
        let anim = app.selected_at.elapsed().as_millis() as u64;
        match app.screen {
            Screen::Library => library::render(frame, inner, app.selected, anim),
            Screen::Snake => snake::render(frame, inner, &app.snake, clock),
            Screen::TicTacToe => tic_tac_toe::render(frame, inner, &app.tic_tac_toe, clock),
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

/// A rounded panel around a board, with an optional state caption set into its
/// bottom edge so it never covers the board.
fn board_block(color: Color, caption: Option<Line<'static>>) -> Block<'static> {
    let block = Block::bordered().border_type(BorderType::Rounded).border_style(fg(color));
    match caption {
        Some(c) => block.title_bottom(c.centered()),
        None => block,
    }
}

/// Shown instead of a screen that cannot fit. `need` is the inner size required.
fn too_small(frame: &mut Frame, area: Rect, need: (u16, u16)) {
    let lines = vec![
        Line::from(Span::styled("Terminal too small", bold(GOLD))),
        Line::from(Span::styled(
            format!("make it at least {}×{}", need.0 + 2, need.1 + 2),
            fg(MUTED),
        )),
    ];
    let top = area.height.saturating_sub(2) / 2;
    let r = Rect { y: area.y + top, height: area.height - top, ..area };
    frame.render_widget(
        Paragraph::new(lines).alignment(Alignment::Center).wrap(Wrap { trim: true }),
        r,
    );
}
