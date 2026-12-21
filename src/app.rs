use std::time::{Duration, Instant};

use crate::games::{tetris::Tetris, tic_tac_toe::TicTacToe};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Welcome,
    Library,
    TicTacToe,
    Tetris,
}

pub struct App {
    pub screen: Screen,
    pub selected: usize,
    pub message: Option<String>,
    pub running: bool,
    pub tic_tac_toe: TicTacToe,
    pub tetris: Tetris,
    pub last_drop: Instant,
}

pub const GAMES: [&str; 6] = [
    "Snake",
    "Tic-Tac-Toe",
    "Pong",
    "Tetris",
    "2048",
    "Minesweeper",
];
pub const ACCENT: ratatui::style::Color = ratatui::style::Color::Rgb(80, 220, 180);

impl Default for App {
    fn default() -> Self {
        Self {
            screen: Screen::Welcome,
            selected: 0,
            message: None,
            running: true,
            tic_tac_toe: TicTacToe::default(),
            tetris: Tetris::default(),
            last_drop: Instant::now(),
        }
    }
}

impl App {
    pub fn update(&mut self) {
        if self.screen == Screen::Tetris && self.last_drop.elapsed() >= Duration::from_millis(650) {
            self.tetris.step();
            self.last_drop = Instant::now();
        }
    }
}
