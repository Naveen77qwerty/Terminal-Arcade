pub mod arrows;
pub mod chess;
pub mod chicken_hope;
pub mod dune_dash;
pub mod game_2048;
pub mod maze_chase;
pub mod minesweeper;
pub mod pong;
pub mod sand_tetris;
pub mod shikaku;
pub mod snake;
pub mod star_swarm;
pub mod sudoku;
pub mod tetris;
pub mod tic_tac_toe;
pub mod word_lock;

/// How hard a CPU opponent plays, or how fast Maze Chase's ghosts move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Easy,
    Normal,
    Hard,
}
