// Not in the app yet: its UI comes on another branch.
#[allow(dead_code)]
pub mod arrows;
pub mod chess;
pub mod game_2048;
pub mod minesweeper;
pub mod pong;
pub mod sand_tetris;
// Not in the app yet: its UI comes on another branch.
#[allow(dead_code)]
pub mod shikaku;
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
