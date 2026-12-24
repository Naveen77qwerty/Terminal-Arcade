pub mod arrows;
pub mod chess;
pub mod game_2048;
pub mod maze_chase;
pub mod minesweeper;
pub mod pong;
pub mod sand_tetris;
pub mod shikaku;
pub mod snake;
pub mod tetris;
pub mod tic_tac_toe;

/// How hard a CPU opponent plays, or how fast Maze Chase's ghosts move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Easy,
    Normal,
    Hard,
}
