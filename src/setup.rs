//! The new-game options offered before a game starts, and what each choice
//! means. Games are indexed as in `app::GAMES`.

use ratatui::layout::Size;

use crate::games::{
    Level,
    chess::Player,
    maze_chase::{Complexity, Settings},
    pong::Side,
    sand_tetris,
};
use crate::ui;

/// One option on the panel, cycled with ←/→.
pub struct Row {
    pub name: &'static str,
    pub choices: &'static [&'static str],
}

const SIZES: &[&str] = &["Small", "Classic", "Large", "Full screen"];
const WIDTHS: &[&str] = &["Narrow", "Classic", "Wide", "Extra wide"];
const ROWS: [&[Row]; 16] = [
    &[Row { name: "Board", choices: SIZES }],
    &[
        Row { name: "Opponent", choices: &["CPU · you are X", "CPU · you are O", "Friend"] },
        Row { name: "CPU level", choices: &["Easy", "Normal", "Unbeatable"] },
    ],
    &[
        Row { name: "Opponent", choices: &["CPU · you play left", "CPU · you play right", "Friend"] },
        Row { name: "CPU level", choices: &["Easy", "Normal", "Hard"] },
    ],
    &[Row { name: "Width", choices: WIDTHS }, Row { name: "Height", choices: SIZES }],
    &[],
    &[Row { name: "Field", choices: &["Beginner", "Intermediate", "Expert", "Full screen"] }],
    &[
        Row { name: "Opponent", choices: &["CPU · you play White", "CPU · you play Black", "Friend"] },
        Row { name: "CPU level", choices: &["Easy", "Normal", "Hard"] },
    ],
    &[Row { name: "Width", choices: WIDTHS }],
    &[Row { name: "Board", choices: SIZES }],
    &[Row { name: "Board", choices: &["Small", "Classic", "Large", "Huge"] }],
    &[
        Row { name: "Maze", choices: &["Simple · long halls", "Classic · arcade style", "Twisty · more turns", "Labyrinth · tight turns"] },
        Row { name: "Difficulty", choices: &["Easy · slow ghosts", "Normal · steady ghosts", "Hard · fast ghosts"] },
        Row { name: "Ghosts", choices: &["1 ghost", "2 ghosts", "3 ghosts", "4 ghosts", "5 ghosts", "6 ghosts", "7 ghosts", "8 ghosts"] },
        Row { name: "Pellets", choices: &["Sparse", "Half", "Most", "Full"] },
    ],
    &[],
    &[],
    &[Row { name: "Level", choices: &["Easy · lots of clues", "Medium", "Hard · few clues"] }],
    &[],
    &[],
];

/// Snake boards, width × height.
const SNAKE: [(i16, i16); 3] = [(16, 10), (30, 16), (44, 22)];
/// Well widths in columns, for Tetris and Sand Tetris alike.
const WIDTH: [usize; 4] = [6, 10, 16, 24];
/// Tetris well heights.
const TETRIS_HEIGHT: [usize; 3] = [16, 20, 28];
/// Minesweeper fields: rows, columns, mines.
const MINEFIELD: [(usize, usize, usize); 3] = [(9, 9, 10), (16, 16, 40), (16, 30, 99)];
/// Arrows boards: rows, columns.
const ARROWS: [(usize, usize); 3] = [(6, 6), (8, 8), (12, 16)];
/// Shikaku boards, rows and columns alike. There is no full screen: a big
/// board takes seconds to check for a single solution.
const SHIKAKU: [usize; 4] = [5, 7, 10, 15];
/// The share of a maze's paths with a pellet, in percent.
const PELLETS: [u32; 4] = [25, 50, 75, 100];

/// The choice on each row a game starts with: classic sizes, beginner mines,
/// white in chess, the CPU on Normal, four ghosts at a normal pace in a
/// maze full of pellets, and medium Sudoku puzzles.
pub const DEFAULT_PICKS: [[usize; 4]; 16] = [
    [1, 0, 0, 0],
    [0, 1, 0, 0],
    [0, 1, 0, 0],
    [1, 1, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 1, 0, 0],
    [1, 0, 0, 0],
    [1, 0, 0, 0],
    [1, 0, 0, 0],
    [1, 1, 3, 3],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [1, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
];

/// The game's options; empty when it starts straight away.
pub fn rows(game: usize) -> &'static [Row] {
    ROWS[game]
}

/// Whether a row applies with these picks: the CPU level does not when
/// playing a friend.
pub fn active(game: usize, row: usize, picks: [usize; 4]) -> bool {
    !(matches!(game, 1 | 2 | 6) && row == 1 && picks[0] == 2)
}

/// A choice as shown on the panel; board choices include their size, which
/// for full screen depends on the terminal.
pub fn label(game: usize, row: usize, pick: usize, term: Size) -> String {
    let name = ROWS[game][row].choices[pick];
    match (game, row) {
        (0, _) => {
            let (w, h) = snake_size(pick, term);
            format!("{name} · {w}×{h}")
        }
        (3 | 7, 0) => format!("{name} · {} columns", WIDTH[pick]),
        (3, _) => format!("{name} · {} rows", tetris_height(pick, term)),
        (5, _) => {
            let (rows, cols, mines) = minefield(pick, term);
            format!("{name} · {cols}×{rows} · {mines} mines")
        }
        (8, _) => {
            let (rows, cols) = arrows_size(pick, term);
            format!("{name} · {cols}×{rows}")
        }
        (9, _) => {
            let (rows, cols) = shikaku_size(pick);
            format!("{name} · {cols}×{rows}")
        }
        (10, 3) => format!("{name} · {}%", PELLETS[pick]),
        _ => name.to_string(),
    }
}

pub fn snake_size(pick: usize, term: Size) -> (i16, i16) {
    SNAKE.get(pick).copied().unwrap_or_else(|| ui::snake_full_screen(term))
}

/// The Tetris well, width × height, for the width and height picks.
pub fn tetris_size(picks: [usize; 4], term: Size) -> (usize, usize) {
    (WIDTH[picks[0]], tetris_height(picks[1], term))
}

fn tetris_height(pick: usize, term: Size) -> usize {
    TETRIS_HEIGHT.get(pick).copied().unwrap_or_else(|| ui::tetris_full_height(term))
}

/// The Sand Tetris well in grains, width × height. Its height is fixed, as
/// sand needs the room to run.
pub fn sand_size(pick: usize) -> (usize, usize) {
    (WIDTH[pick] * sand_tetris::GRAIN as usize, sand_tetris::HEIGHT)
}

pub fn minefield(pick: usize, term: Size) -> (usize, usize, usize) {
    MINEFIELD.get(pick).copied().unwrap_or_else(|| ui::minesweeper_full_screen(term))
}

/// The Arrows board, rows × columns.
pub fn arrows_size(pick: usize, term: Size) -> (usize, usize) {
    ARROWS.get(pick).copied().unwrap_or_else(|| ui::arrows_full_screen(term))
}

/// The Shikaku board, rows × columns.
pub fn shikaku_size(pick: usize) -> (usize, usize) {
    (SHIKAKU[pick], SHIKAKU[pick])
}

/// How winding the maze is, how fast the ghosts move, how many give chase,
/// and the share of the paths with a pellet.
pub fn maze_chase(picks: [usize; 4]) -> Settings {
    let maze = [Complexity::Simple, Complexity::Classic, Complexity::Twisty, Complexity::Labyrinth][picks[0]];
    Settings { maze, level: level(picks[1]), ghosts: picks[2] + 1, percent: PELLETS[picks[3]] }
}

/// How many clues a Sudoku puzzle keeps.
pub fn sudoku_level(pick: usize) -> Level {
    level(pick)
}

/// The mark the CPU plays and its level, or `None` against a friend.
pub fn tic_tac_toe_cpu(picks: [usize; 4]) -> Option<(char, Level)> {
    let mark = match picks[0] {
        0 => 'O',
        1 => 'X',
        _ => return None,
    };
    Some((mark, level(picks[1])))
}

/// The side the CPU plays and its level, or `None` against a friend.
pub fn pong_cpu(picks: [usize; 4]) -> Option<(Side, Level)> {
    let side = match picks[0] {
        0 => Side::Right,
        1 => Side::Left,
        _ => return None,
    };
    Some((side, level(picks[1])))
}

/// The side the CPU plays in chess and its level, or `None` against a
/// friend.
pub fn chess_cpu(picks: [usize; 4]) -> Option<(Player, Level)> {
    let side = match picks[0] {
        0 => Player::Black,
        1 => Player::White,
        _ => return None,
    };
    Some((side, level(picks[1])))
}

fn level(pick: usize) -> Level {
    [Level::Easy, Level::Normal, Level::Hard][pick]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pick_has_a_label() {
        let term = Size::new(120, 40);
        for (game, rows) in ROWS.iter().enumerate() {
            for (row, r) in rows.iter().enumerate() {
                assert!(DEFAULT_PICKS[game][row] < r.choices.len());
                for pick in 0..r.choices.len() {
                    assert!(!label(game, row, pick, term).is_empty());
                }
            }
        }
    }

    #[test]
    fn labels_show_board_sizes() {
        let term = Size::new(80, 24);
        assert_eq!(label(0, 0, 0, term), "Small · 16×10");
        assert_eq!(label(5, 0, 2, term), "Expert · 30×16 · 99 mines");
        assert_eq!(label(3, 0, 2, term), "Wide · 16 columns");
        assert_eq!(label(3, 1, 3, term), "Full screen · 20 rows");
        assert_eq!(label(7, 0, 0, term), "Narrow · 6 columns");
        assert_eq!(tetris_size([3, 0, 0, 0], term), (24, 16));
        assert_eq!(sand_size(1), (30, 40), "classic is ten blocks of three grains");
        assert_eq!(label(8, 0, 2, term), "Large · 16×12");
        assert_eq!(arrows_size(3, term), (20, 37), "full screen fills 80×24");
        assert_eq!(label(9, 0, 3, term), "Huge · 15×15");
        assert_eq!(label(10, 0, 1, term), "Classic · arcade style");
        assert_eq!(label(10, 1, 0, term), "Easy · slow ghosts");
        assert_eq!(label(10, 2, 0, term), "1 ghost");
        assert_eq!(label(10, 3, 1, term), "Half · 50%");
        assert_eq!(maze_chase(DEFAULT_PICKS[10]), Settings::default());
        let chosen = Settings { maze: Complexity::Labyrinth, level: Level::Hard, ghosts: 8, percent: 25 };
        assert_eq!(maze_chase([3, 2, 7, 0]), chosen);
        assert_eq!(label(13, 0, 0, term), "Easy · lots of clues");
        assert_eq!(sudoku_level(DEFAULT_PICKS[13][0]), Level::Normal);
    }

    #[test]
    fn opponents_map_to_the_cpu_seat() {
        assert_eq!(tic_tac_toe_cpu([0, 2, 0, 0]), Some(('O', Level::Hard)));
        assert_eq!(tic_tac_toe_cpu([1, 0, 0, 0]), Some(('X', Level::Easy)));
        assert_eq!(tic_tac_toe_cpu([2, 1, 0, 0]), None);
        assert_eq!(pong_cpu([0, 1, 0, 0]), Some((Side::Right, Level::Normal)));
        assert_eq!(pong_cpu([1, 1, 0, 0]), Some((Side::Left, Level::Normal)));
        assert_eq!(pong_cpu([2, 1, 0, 0]), None);
        assert_eq!(chess_cpu([0, 2, 0, 0]), Some((Player::Black, Level::Hard)));
        assert_eq!(chess_cpu([1, 0, 0, 0]), Some((Player::White, Level::Easy)));
        assert_eq!(chess_cpu([2, 1, 0, 0]), None);
        assert!(!active(1, 1, [2, 0, 0, 0]) && active(1, 1, [0, 0, 0, 0]) && active(0, 0, [3, 0, 0, 0]));
        assert!(!active(6, 1, [2, 1, 0, 0]) && active(6, 1, [1, 1, 0, 0]), "no CPU level against a friend");
    }
}
