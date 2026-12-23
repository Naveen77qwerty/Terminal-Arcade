pub mod chess;
pub mod game_2048;
pub mod minesweeper;
pub mod pong;
pub mod sand_tetris;
pub mod snake;
pub mod tetris;
pub mod tic_tac_toe;

/// How hard a CPU opponent plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Easy,
    Normal,
    Hard,
}
