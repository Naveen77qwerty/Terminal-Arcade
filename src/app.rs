use std::time::{Duration, Instant};

use crate::games::{game_2048::Game2048, minesweeper::Minesweeper, pong::Pong, snake::Snake, tetris::Tetris, tic_tac_toe::TicTacToe};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Welcome,
    Library,
    TicTacToe,
    Tetris,
    Pong,
    Snake,
    Game2048,
    Minesweeper,
}

pub struct App {
    pub screen: Screen,
    pub selected: usize,
    pub message: Option<String>,
    pub running: bool,
    pub tic_tac_toe: TicTacToe,
    pub tetris: Tetris,
    pub pong: Pong,
    pub snake: Snake,
    pub game_2048: Game2048,
    pub minesweeper: Minesweeper,
    pub last_drop: Instant,
    /// When the app started; the clock for small screen animations.
    pub started: Instant,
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
            pong: Pong::default(),
            snake: Snake::default(),
            game_2048: Game2048::default(),
            minesweeper: Minesweeper::default(),
            last_drop: Instant::now(),
            started: Instant::now(),
        }
    }
}

impl App {
    pub fn update(&mut self) {
        if self.screen == Screen::Tetris && self.last_drop.elapsed() >= Duration::from_millis(650) {
            self.tetris.step();
            self.last_drop = Instant::now();
        }
        if self.screen == Screen::Pong {
            let dt = self.last_drop.elapsed().as_secs_f32().min(0.05);
            self.pong.update(dt);
            self.last_drop = Instant::now();
        }
        if self.screen == Screen::Snake && self.last_drop.elapsed() >= Duration::from_millis(150) { self.snake.step(); self.last_drop = Instant::now(); }
    }
}
