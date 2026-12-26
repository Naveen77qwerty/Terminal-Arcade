use std::time::Instant;

use crate::app::{App, GAMES, Screen};
use crate::games::{arrows::Arrows, chicken_hope::ChickenHope, dune_dash::DuneDash, maze_chase::MazeChase, minesweeper::Minesweeper, sand_tetris::SandTetris, shikaku::Shikaku, snake::Snake, star_swarm::StarSwarm, sudoku::Sudoku, tetris::Tetris, word_lock::WordLock};
use crate::setup;
use crossterm::event::KeyCode;

pub fn handle_key(app: &mut App, key: KeyCode) {
    if app.message.take().is_some() {
        return;
    }
    match app.screen {
        Screen::Welcome => match key {
            KeyCode::Enter | KeyCode::Char(' ') => {
                app.screen = Screen::Library;
                app.selected_at = std::time::Instant::now();
            }
            KeyCode::Char('q' | 'Q') | KeyCode::Esc => app.running = false,
            _ => {}
        },
        Screen::Library if app.setup.is_some() => setup_key(app, key),
        Screen::Library if app.search.is_some() => search_key(app, key),
        Screen::Library => match key {
            KeyCode::Esc | KeyCode::Backspace => app.screen = Screen::Welcome,
            KeyCode::Char('q' | 'Q') => app.running = false,
            KeyCode::Char('/') => app.search = Some(String::new()),
            KeyCode::Enter => open(app),
            other => navigate(app, other),
        },
        Screen::TicTacToe => match key {
            KeyCode::Esc => app.screen = Screen::Library,
            KeyCode::Char('q' | 'Q') => app.running = false,
            other => {
                let before = app.tic_tac_toe.board;
                app.tic_tac_toe.handle_key(other);
                if app.tic_tac_toe.board != before {
                    // The CPU's thinking time counts from the latest move.
                    app.last_drop = Instant::now();
                }
            }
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
        Screen::Chess => match key {
            KeyCode::Esc => app.screen = Screen::Library,
            KeyCode::Char('q' | 'Q') => app.running = false,
            other => {
                let before = app.chess.moves;
                app.chess.handle_key(other);
                if app.chess.moves != before {
                    // The CPU's thinking time counts from the latest move.
                    app.last_drop = Instant::now();
                }
            }
        },
        Screen::SandTetris => match key {
            KeyCode::Esc => app.screen = Screen::Library,
            KeyCode::Char('q' | 'Q') => app.running = false,
            other => app.sand_tetris.handle_key(other),
        },
        Screen::Arrows => match key {
            KeyCode::Esc => app.screen = Screen::Library,
            KeyCode::Char('q' | 'Q') => app.running = false,
            other => {
                let before = app.arrows.shots;
                app.arrows.handle_key(other);
                if app.arrows.shots != before {
                    // The screen animates each pick from this moment.
                    app.last_drop = Instant::now();
                }
            }
        },
        Screen::Shikaku => match key {
            KeyCode::Esc => app.screen = Screen::Library,
            KeyCode::Char('q' | 'Q') => app.running = false,
            other => app.shikaku.handle_key(other),
        },
        Screen::MazeChase => match key {
            KeyCode::Esc => app.screen = Screen::Library,
            KeyCode::Char('q' | 'Q') => app.running = false,
            other => app.maze_chase.handle_key(other),
        },
        Screen::DuneDash => match key {
            KeyCode::Esc => app.screen = Screen::Library,
            KeyCode::Char('q' | 'Q') => app.running = false,
            other => app.dune_dash.handle_key(other),
        },
        // Every letter types, so q does not quit here.
        Screen::WordLock => match key {
            KeyCode::Esc => app.screen = Screen::Library,
            other => app.word_lock.handle_key(other),
        },
        Screen::Sudoku => match key {
            KeyCode::Esc => app.screen = Screen::Library,
            KeyCode::Char('q' | 'Q') => app.running = false,
            other => app.sudoku.handle_key(other),
        },
        Screen::StarSwarm => match key {
            KeyCode::Esc => app.screen = Screen::Library,
            KeyCode::Char('q' | 'Q') => app.running = false,
            other => app.star_swarm.handle_key(other),
        },
        Screen::ChickenHope => match key {
            KeyCode::Esc => app.screen = Screen::Library,
            KeyCode::Char('q' | 'Q') => app.running = false,
            other => app.chicken_hope.handle_key(other),
        },
    }
}

/// Keys while searching the library: typing narrows the games to those whose
/// name matches, the arrow keys move among them, Enter opens the selected one,
/// and Esc (or Backspace once the search is empty) stops searching.
fn search_key(app: &mut App, key: KeyCode) {
    let Some(query) = app.search.as_mut() else {
        return;
    };
    match key {
        KeyCode::Esc => app.search = None,
        KeyCode::Enter => open(app),
        KeyCode::Backspace if query.is_empty() => app.search = None,
        KeyCode::Backspace => {
            query.pop();
            select_a_match(app);
        }
        KeyCode::Char(c) => {
            query.push(c);
            select_a_match(app);
        }
        KeyCode::Left | KeyCode::Right | KeyCode::Up | KeyCode::Down => navigate(app, key),
        _ => {}
    }
}

/// If the search hides the selected game, select the first one it shows.
fn select_a_match(app: &mut App) {
    let shown = app.shown();
    if !shown.contains(&app.selected)
        && let Some(&first) = shown.first()
    {
        select(app, first);
    }
}

/// Move the library selection among the games shown, as they sit in the grid.
fn navigate(app: &mut App, key: KeyCode) {
    let shown = app.shown();
    let Some(at) = shown.iter().position(|&g| g == app.selected) else {
        return;
    };
    let cols = app.library_cols;
    let to = match key {
        KeyCode::Left | KeyCode::Char('h') => at.checked_sub(1),
        KeyCode::Right | KeyCode::Char('l') => Some(at + 1),
        KeyCode::Up | KeyCode::Char('k') => at.checked_sub(cols),
        KeyCode::Down | KeyCode::Char('j') => Some(at + cols),
        _ => None,
    };
    if let Some(&game) = to.and_then(|i| shown.get(i)) {
        select(app, game);
    }
}

/// Open the selected game's new-game panel, or start it if it has no options.
/// Nothing happens while a search hides it.
fn open(app: &mut App) {
    if !app.shown().contains(&app.selected) {
        return;
    }
    if setup::rows(app.selected).is_empty() {
        start(app);
    } else {
        app.setup = Some(0);
    }
}

/// Keys while the new-game panel is open: ↑/↓ pick an option, ←/→ change it.
fn setup_key(app: &mut App, key: KeyCode) {
    let (game, row) = (app.selected, app.setup.unwrap_or(0));
    let rows = setup::rows(game);
    let picks = app.picks[game];
    let n = rows[row].choices.len();
    match key {
        KeyCode::Esc | KeyCode::Backspace => app.setup = None,
        KeyCode::Char('q' | 'Q') => app.running = false,
        KeyCode::Enter | KeyCode::Char(' ') => {
            app.setup = None;
            start(app);
        }
        KeyCode::Up | KeyCode::Char('k') => {
            if let Some(r) = (0..row).rev().find(|&r| setup::active(game, r, picks)) {
                app.setup = Some(r);
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if let Some(r) = (row + 1..rows.len()).find(|&r| setup::active(game, r, picks)) {
                app.setup = Some(r);
            }
        }
        KeyCode::Left | KeyCode::Char('h') => app.picks[game][row] = (picks[row] + n - 1) % n,
        KeyCode::Right | KeyCode::Char('l') => app.picks[game][row] = (picks[row] + 1) % n,
        _ => {}
    }
}

/// Start the selected game with its chosen options. Full-screen boards are
/// measured against the terminal now. Back in the library, every game shows
/// again.
fn start(app: &mut App) {
    app.search = None;
    let picks = app.picks[app.selected];
    app.last_drop = Instant::now();
    match app.selected {
        0 => {
            let (w, h) = setup::snake_size(picks[0], app.term);
            app.snake = Snake::new(w, h);
            app.screen = Screen::Snake;
        }
        1 => {
            app.tic_tac_toe.reset();
            app.tic_tac_toe.cpu = setup::tic_tac_toe_cpu(picks);
            app.screen = Screen::TicTacToe;
        }
        2 => {
            app.pong.cpu = setup::pong_cpu(picks);
            app.pong.reset();
            app.screen = Screen::Pong;
        }
        3 => {
            let (w, h) = setup::tetris_size(picks, app.term);
            app.tetris = Tetris::new(w, h);
            app.screen = Screen::Tetris;
        }
        4 => {
            app.game_2048.reset();
            app.screen = Screen::Game2048;
        }
        5 => {
            let (rows, cols, mines) = setup::minefield(picks[0], app.term);
            app.minesweeper = Minesweeper::new(rows, cols, mines);
            app.screen = Screen::Minesweeper;
        }
        6 => {
            app.chess.cpu = setup::chess_cpu(picks);
            app.chess.reset();
            app.screen = Screen::Chess;
        }
        7 => {
            let (w, h) = setup::sand_size(picks[0]);
            app.sand_tetris = SandTetris::new(w, h);
            app.screen = Screen::SandTetris;
        }
        8 => {
            let (rows, cols) = setup::arrows_size(picks[0], app.term);
            app.arrows = Arrows::new(rows, cols);
            app.screen = Screen::Arrows;
        }
        9 => {
            let (rows, cols) = setup::shikaku_size(picks[0]);
            app.shikaku = Shikaku::new(rows, cols);
            app.screen = Screen::Shikaku;
        }
        10 => {
            app.maze_chase = MazeChase::new(setup::maze_chase(picks));
            app.screen = Screen::MazeChase;
        }
        11 => {
            // The best score lasts as long as the app.
            let best = app.dune_dash.best;
            app.dune_dash = DuneDash::new();
            app.dune_dash.best = best;
            app.screen = Screen::DuneDash;
        }
        12 => {
            app.word_lock = WordLock::new();
            app.screen = Screen::WordLock;
        }
        13 => {
            app.sudoku = Sudoku::new(setup::sudoku_level(picks[0]));
            app.screen = Screen::Sudoku;
        }
        14 => {
            let best = app.star_swarm.best;
            app.star_swarm = StarSwarm::new();
            app.star_swarm.best = best;
            app.screen = Screen::StarSwarm;
        }
        15 => {
            let best = app.chicken_hope.best;
            app.chicken_hope = ChickenHope::new();
            app.chicken_hope.best = best;
            app.screen = Screen::ChickenHope;
        }
        _ => app.message = Some(format!("{} is coming soon", GAMES[app.selected])),
    }
}

/// Move the library selection and restart the card's selection animation.
fn select(app: &mut App, index: usize) {
    app.selected = index;
    app.selected_at = std::time::Instant::now();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::maze_chase::{Complexity, Settings};

    #[test]
    fn arrows_follow_the_grid_columns() {
        let mut app = App { screen: Screen::Library, ..App::default() };
        app.library_cols = 2;
        handle_key(&mut app, KeyCode::Down);
        assert_eq!(app.selected, 2);
        app.library_cols = 3;
        handle_key(&mut app, KeyCode::Down);
        assert_eq!(app.selected, 5);
        handle_key(&mut app, KeyCode::Down);
        assert_eq!(app.selected, 8);
        handle_key(&mut app, KeyCode::Down);
        assert_eq!(app.selected, 11);
        handle_key(&mut app, KeyCode::Down);
        assert_eq!(app.selected, 14);
        handle_key(&mut app, KeyCode::Down);
        assert_eq!(app.selected, 14, "nothing below the last row");
        handle_key(&mut app, KeyCode::Left);
        assert_eq!(app.selected, 13);
    }

    fn press(app: &mut App, keys: &[KeyCode]) {
        for &key in keys {
            handle_key(app, key);
        }
    }

    #[test]
    fn the_panel_starts_games_with_the_chosen_options() {
        let mut app = App { screen: Screen::Library, term: ratatui::layout::Size::new(100, 30), ..App::default() };
        // Snake: Classic → Small.
        press(&mut app, &[KeyCode::Enter, KeyCode::Left, KeyCode::Enter]);
        assert_eq!(app.screen, Screen::Snake);
        assert_eq!((app.snake.width, app.snake.height), (16, 10));
        // Minesweeper, full screen.
        app.screen = Screen::Library;
        app.selected = 5;
        press(&mut app, &[KeyCode::Enter, KeyCode::Left, KeyCode::Enter]);
        assert_eq!((app.minesweeper.rows, app.minesweeper.cols), (26, 32));
        // Tic-Tac-Toe: play O against an unbeatable CPU.
        app.screen = Screen::Library;
        app.selected = 1;
        press(&mut app, &[KeyCode::Enter, KeyCode::Right, KeyCode::Down, KeyCode::Right, KeyCode::Enter]);
        assert_eq!(app.tic_tac_toe.cpu, Some(('X', crate::games::Level::Hard)));
        // The choices are remembered; Esc closes the panel without starting.
        app.screen = Screen::Library;
        press(&mut app, &[KeyCode::Enter, KeyCode::Esc]);
        assert_eq!((app.screen, app.setup, app.picks[1]), (Screen::Library, None, [1, 2, 0, 0]));
    }

    #[test]
    fn the_level_row_is_skipped_against_a_friend() {
        let mut app = App { screen: Screen::Library, selected: 2, ..App::default() };
        press(&mut app, &[KeyCode::Enter, KeyCode::Left, KeyCode::Down]);
        assert_eq!(app.picks[2][0], 2, "Friend");
        assert_eq!(app.setup, Some(0), "CPU level is not focusable");
        press(&mut app, &[KeyCode::Enter]);
        assert_eq!((app.screen, app.pong.cpu), (Screen::Pong, None));
        // Chess too: a friend takes the other side.
        app.screen = Screen::Library;
        app.selected = 6;
        press(&mut app, &[KeyCode::Enter, KeyCode::Left, KeyCode::Down]);
        assert_eq!((app.picks[6][0], app.setup), (2, Some(0)));
        press(&mut app, &[KeyCode::Enter]);
        assert_eq!((app.screen, app.chess.cpu), (Screen::Chess, None));
    }

    #[test]
    fn both_tetris_games_start_at_the_chosen_width() {
        let mut app = App { screen: Screen::Library, selected: 3, ..App::default() };
        // Tetris: Classic → Wide, then Classic → Small height.
        press(&mut app, &[KeyCode::Enter, KeyCode::Right, KeyCode::Down, KeyCode::Left, KeyCode::Enter]);
        assert_eq!((app.screen, app.tetris.width, app.tetris.height), (Screen::Tetris, 16, 16));
        // Sand Tetris: Classic → Narrow, six blocks of three grains.
        app.screen = Screen::Library;
        app.selected = 7;
        press(&mut app, &[KeyCode::Enter, KeyCode::Left, KeyCode::Enter]);
        assert_eq!((app.screen, app.sand_tetris.width), (Screen::SandTetris, 18));
    }

    #[test]
    fn arrows_starts_at_the_chosen_size() {
        let mut app = App { screen: Screen::Library, selected: 8, ..App::default() };
        // Classic → Large.
        press(&mut app, &[KeyCode::Enter, KeyCode::Right, KeyCode::Enter]);
        assert_eq!((app.screen, app.arrows.rows, app.arrows.cols), (Screen::Arrows, 12, 16));
        press(&mut app, &[KeyCode::Right, KeyCode::Enter]);
        assert_eq!(app.arrows.cursor, (0, 1), "keys reach the game");
        press(&mut app, &[KeyCode::Esc]);
        assert_eq!(app.screen, Screen::Library);
    }

    #[test]
    fn shikaku_starts_at_the_chosen_size() {
        let mut app = App { screen: Screen::Library, selected: 9, ..App::default() };
        // Classic → Large.
        press(&mut app, &[KeyCode::Enter, KeyCode::Right, KeyCode::Enter]);
        assert_eq!((app.screen, app.shikaku.rows, app.shikaku.cols), (Screen::Shikaku, 10, 10));
        press(&mut app, &[KeyCode::Enter, KeyCode::Right]);
        assert_eq!(app.shikaku.anchor, Some((0, 0)), "keys reach the game");
        press(&mut app, &[KeyCode::Esc]);
        assert_eq!(app.screen, Screen::Library);
    }

    #[test]
    fn maze_chase_starts_with_the_chosen_options() {
        let mut app = App { screen: Screen::Library, selected: 10, ..App::default() };
        // Classic → Twisty, Normal → Hard, four ghosts → two, every path →
        // half of them.
        press(&mut app, &[KeyCode::Enter, KeyCode::Right, KeyCode::Down, KeyCode::Right]);
        press(&mut app, &[KeyCode::Down, KeyCode::Left, KeyCode::Left, KeyCode::Down, KeyCode::Left, KeyCode::Left]);
        press(&mut app, &[KeyCode::Enter]);
        let g = &app.maze_chase;
        let chosen = Settings { maze: Complexity::Twisty, level: crate::games::Level::Hard, ghosts: 2, percent: 50 };
        assert_eq!((app.screen, g.settings, g.ghosts.len()), (Screen::MazeChase, chosen, 2));
        press(&mut app, &[KeyCode::Char(' ')]);
        assert!(app.maze_chase.paused, "keys reach the game");
        press(&mut app, &[KeyCode::Esc]);
        assert_eq!(app.screen, Screen::Library);
    }

    #[test]
    fn searching_narrows_the_library_by_name() {
        let mut app = App { screen: Screen::Library, library_cols: 2, ..App::default() };
        press(&mut app, &[KeyCode::Char('/'), KeyCode::Char('T'), KeyCode::Char('e'), KeyCode::Char('t')]);
        assert_eq!(app.shown(), [3, 7], "Tetris and Sand Tetris, ignoring case");
        assert_eq!(app.selected, 3, "the selection moves to the first match");
        press(&mut app, &[KeyCode::Right]);
        assert_eq!(app.selected, 7);
        press(&mut app, &[KeyCode::Right, KeyCode::Down]);
        assert_eq!(app.selected, 7, "the arrows stay among the matches");
        // Opening a match and starting it shows every game again afterwards.
        press(&mut app, &[KeyCode::Enter, KeyCode::Enter]);
        assert_eq!((app.screen, app.search.as_deref()), (Screen::SandTetris, None));
    }

    #[test]
    fn while_searching_letters_type_instead_of_acting() {
        let mut app = App { screen: Screen::Library, library_cols: 2, ..App::default() };
        press(&mut app, &[KeyCode::Char('/'), KeyCode::Char('q'), KeyCode::Char('j'), KeyCode::Char('h')]);
        assert!(app.running, "q did not quit");
        assert_eq!((app.search.as_deref(), app.selected), (Some("qjh"), 0));
        assert!(app.shown().is_empty());
        press(&mut app, &[KeyCode::Enter]);
        assert_eq!((app.screen, app.setup), (Screen::Library, None), "nothing to open");
    }

    #[test]
    fn esc_or_backspace_stop_searching() {
        let mut app = App { screen: Screen::Library, ..App::default() };
        press(&mut app, &[KeyCode::Char('/'), KeyCode::Char('c'), KeyCode::Char('h'), KeyCode::Esc]);
        assert_eq!((app.screen, app.search.as_deref()), (Screen::Library, None));
        assert_eq!(app.selected, 6, "chess stays selected");
        press(&mut app, &[KeyCode::Char('/'), KeyCode::Char('x'), KeyCode::Backspace]);
        assert_eq!(app.search.as_deref(), Some(""), "the first backspace deletes");
        press(&mut app, &[KeyCode::Backspace]);
        assert_eq!((app.screen, app.search.as_deref()), (Screen::Library, None), "the next one stops");
        press(&mut app, &[KeyCode::Esc]);
        assert_eq!(app.screen, Screen::Welcome, "then Esc goes home as usual");
    }

    #[test]
    fn games_without_options_start_at_once() {
        let mut app = App { screen: Screen::Library, selected: 4, ..App::default() };
        press(&mut app, &[KeyCode::Enter]);
        assert_eq!(app.screen, Screen::Game2048);
    }

    #[test]
    fn in_word_lock_letters_type_even_q() {
        let mut app = App { screen: Screen::Library, selected: 12, ..App::default() };
        press(&mut app, &[KeyCode::Enter]);
        assert_eq!(app.screen, Screen::WordLock);
        press(&mut app, &[KeyCode::Char('q'), KeyCode::Char('R'), KeyCode::Char('h')]);
        assert!(app.running, "q typed instead of quitting");
        assert_eq!(app.word_lock.typed, "qrh");
        press(&mut app, &[KeyCode::Esc]);
        assert_eq!(app.screen, Screen::Library);
    }

    #[test]
    fn sudoku_starts_at_the_chosen_level() {
        let mut app = App { screen: Screen::Library, selected: 13, ..App::default() };
        // Medium → Hard.
        press(&mut app, &[KeyCode::Enter, KeyCode::Right, KeyCode::Enter]);
        assert_eq!((app.screen, app.sudoku.level), (Screen::Sudoku, crate::games::Level::Hard));
        press(&mut app, &[KeyCode::Left]);
        assert_eq!(app.sudoku.cursor, (4, 3), "keys reach the game");
        press(&mut app, &[KeyCode::Char('q')]);
        assert!(!app.running);
    }

    #[test]
    fn star_swarm_starts_at_once_and_keeps_the_best_score() {
        let mut app = App { screen: Screen::Library, selected: 14, ..App::default() };
        app.star_swarm.best = 450;
        press(&mut app, &[KeyCode::Enter]);
        assert_eq!((app.screen, app.star_swarm.wave, app.star_swarm.best), (Screen::StarSwarm, 1, 450));
        press(&mut app, &[KeyCode::Char('p')]);
        assert!(app.star_swarm.paused, "keys reach the game");
        press(&mut app, &[KeyCode::Esc]);
        assert_eq!(app.screen, Screen::Library);
    }

    #[test]
    fn dune_dash_starts_at_once_and_keeps_the_best_score() {
        let mut app = App { screen: Screen::Library, selected: 11, ..App::default() };
        app.dune_dash.best = 321;
        press(&mut app, &[KeyCode::Enter]);
        assert_eq!((app.screen, app.dune_dash.started, app.dune_dash.best), (Screen::DuneDash, false, 321));
        press(&mut app, &[KeyCode::Char(' ')]);
        assert!(app.dune_dash.started, "keys reach the game");
        press(&mut app, &[KeyCode::Esc]);
        assert_eq!(app.screen, Screen::Library);
    }
}
