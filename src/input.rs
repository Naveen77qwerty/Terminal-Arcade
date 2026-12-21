use crate::app::{App, GAMES, Screen};
use crossterm::event::KeyCode;

pub fn handle_key(app: &mut App, key: KeyCode) {
    if app.message.take().is_some() {
        return;
    }
    match app.screen {
        Screen::Welcome => match key {
            KeyCode::Enter | KeyCode::Char(' ') => app.screen = Screen::Library,
            KeyCode::Char('q' | 'Q') | KeyCode::Esc => app.running = false,
            _ => {}
        },
        Screen::Library => match key {
            KeyCode::Esc | KeyCode::Backspace => app.screen = Screen::Welcome,
            KeyCode::Char('q' | 'Q') => app.running = false,
            KeyCode::Left | KeyCode::Char('h') if !app.selected.is_multiple_of(3) => {
                app.selected -= 1
            }
            KeyCode::Right | KeyCode::Char('l') if app.selected % 3 < 2 => app.selected += 1,
            KeyCode::Up | KeyCode::Char('k') if app.selected >= 3 => app.selected -= 3,
            KeyCode::Down | KeyCode::Char('j') if app.selected + 3 < GAMES.len() => {
                app.selected += 3
            }
            KeyCode::Enter if app.selected == 1 => {
                app.tic_tac_toe.reset();
                app.screen = Screen::TicTacToe
            }
            KeyCode::Enter if app.selected == 3 => {
                app.tetris.reset();
                app.screen = Screen::Tetris
            }
            KeyCode::Enter if app.selected == 2 => {
                app.pong.reset();
                app.last_drop = std::time::Instant::now();
                app.screen = Screen::Pong;
            }
            KeyCode::Enter if app.selected == 4 => { app.game_2048.reset(); app.screen = Screen::Game2048; }
            KeyCode::Enter if app.selected == 0 => { app.snake.reset(); app.last_drop = std::time::Instant::now(); app.screen = Screen::Snake; }
            KeyCode::Enter if app.selected == 5 => { app.minesweeper.reset(); app.screen = Screen::Minesweeper; }
            KeyCode::Enter => app.message = Some(format!("{} is coming soon", GAMES[app.selected])),
            _ => {}
        },
        Screen::TicTacToe => match key {
            KeyCode::Esc => app.screen = Screen::Library,
            KeyCode::Char('q' | 'Q') => app.running = false,
            other => app.tic_tac_toe.handle_key(other),
        },
        Screen::Tetris => match key {
            KeyCode::Esc => app.screen = Screen::Library,
            KeyCode::Char('q' | 'Q') => app.running = false,
            other => app.tetris.handle_key(other),
        },
        Screen::Pong => match key {
            KeyCode::Esc => app.screen = Screen::Library,
            KeyCode::Char('q' | 'Q') => app.running = false,
            other => app.pong.handle_key(other),
        },
        Screen::Game2048 => match key { KeyCode::Esc => app.screen = Screen::Library, KeyCode::Char('q' | 'Q') => app.running = false, KeyCode::Char('r') => app.game_2048.reset(), other => app.game_2048.move_dir(other) },
        Screen::Minesweeper => match key { KeyCode::Esc => app.screen = Screen::Library, KeyCode::Char('q' | 'Q') => app.running = false, other => app.minesweeper.handle_key(other) },
        Screen::Snake => match key { KeyCode::Esc => app.screen = Screen::Library, KeyCode::Char('q' | 'Q') => app.running = false, other => app.snake.handle_key(other) },
    }
}
