mod arrows;
mod cards;
mod chess;
mod chicken_hope;
mod dune_dash;
mod game_2048;
mod library;
mod maze_chase;
mod minesweeper;
mod options;
mod pixels;
mod pong;
mod sand_tetris;
mod shikaku;
mod snake;
mod star_swarm;
mod sudoku;
mod tetris;
mod theme;
mod tic_tac_toe;
mod welcome;
mod word_lock;

use crate::app::{App, Screen};
use ratatui::{
    Frame,
    layout::{Alignment, Rect, Size},
    style::Color,
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Paragraph, Wrap},
};
use theme::{ACCENT, GOLD, MUTED, TEXT, bold, fg, hints};

pub use arrows::full_screen as arrows_full_screen;
pub use minesweeper::full_screen as minesweeper_full_screen;
pub use snake::full_screen as snake_full_screen;
pub use tetris::full_height as tetris_full_height;

/// How many columns the library grid uses in a terminal of this size. Input
/// reads it so the arrow keys follow what is on screen.
pub fn library_columns(size: Size, count: usize) -> usize {
    library::columns(size.width.saturating_sub(2), count)
}

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let clock = app.started.elapsed().as_millis() as u64;
    if app.screen == Screen::Welcome {
        welcome::render(frame, area, clock);
    } else {
        let (name, status, keys) = match app.screen {
            Screen::Library if app.setup.is_some() => ("NEW GAME", library::status(), options::KEYS),
            Screen::Library if app.search.is_some() => ("LIBRARY", library::status(), library::SEARCH_KEYS),
            Screen::Library => ("LIBRARY", library::status(), library::KEYS),
            Screen::Snake => ("SNAKE", snake::status(&app.snake), snake::KEYS),
            Screen::TicTacToe => ("TIC-TAC-TOE", tic_tac_toe::status(&app.tic_tac_toe), tic_tac_toe::KEYS),
            Screen::Pong => ("PONG", pong::status(&app.pong), pong::keys(&app.pong)),
            Screen::Tetris => ("TETRIS", tetris::status(&app.tetris), tetris::KEYS),
            Screen::Game2048 => ("2048", game_2048::status(&app.game_2048), game_2048::KEYS),
            Screen::Minesweeper => ("MINESWEEPER", minesweeper::status(&app.minesweeper), minesweeper::KEYS),
            Screen::Chess => ("CHESS", chess::status(&app.chess), chess::KEYS),
            Screen::SandTetris => ("SAND TETRIS", sand_tetris::status(&app.sand_tetris), sand_tetris::KEYS),
            Screen::Arrows => ("ARROWS", arrows::status(&app.arrows), arrows::KEYS),
            Screen::Shikaku => ("SHIKAKU", shikaku::status(&app.shikaku), shikaku::keys(&app.shikaku)),
            Screen::MazeChase => ("MAZE CHASE", maze_chase::status(&app.maze_chase), maze_chase::KEYS),
            Screen::DuneDash => ("DUNE DASH", dune_dash::status(&app.dune_dash), dune_dash::KEYS),
            Screen::WordLock => ("WORD LOCK", word_lock::status(&app.word_lock), word_lock::KEYS),
            Screen::Sudoku => ("SUDOKU", sudoku::status(&app.sudoku), sudoku::KEYS),
            Screen::StarSwarm => ("STAR SWARM", star_swarm::status(&app.star_swarm), star_swarm::KEYS),
            Screen::ChickenHope => ("CHICKEN HOPE", chicken_hope::status(&app.chicken_hope), chicken_hope::KEYS),
            Screen::Welcome => unreachable!(),
        };
        let inner = chrome(frame, area, name, status, keys);
        let anim = app.selected_at.elapsed().as_millis() as u64;
        match app.screen {
            Screen::Library => {
                library::render(frame, inner, &app.shown(), app.selected, anim, app.search.as_deref());
                if let Some(focus) = app.setup {
                    let term = Size::new(area.width, area.height);
                    options::render(frame, inner, app.selected, focus, app.picks[app.selected], term);
                }
            }
            Screen::Snake => snake::render(frame, inner, &app.snake, clock),
            Screen::TicTacToe => tic_tac_toe::render(frame, inner, &app.tic_tac_toe, clock),
            Screen::Pong => pong::render(frame, inner, &app.pong),
            Screen::Tetris => tetris::render(frame, inner, &app.tetris),
            Screen::Game2048 => game_2048::render(frame, inner, &app.game_2048),
            Screen::Minesweeper => minesweeper::render(frame, inner, &app.minesweeper),
            Screen::Chess => chess::render(frame, inner, &app.chess, clock),
            Screen::SandTetris => sand_tetris::render(frame, inner, &app.sand_tetris),
            Screen::Arrows => arrows::render(frame, inner, &app.arrows, app.last_drop.elapsed().as_millis() as u64),
            Screen::Shikaku => shikaku::render(frame, inner, &app.shikaku),
            Screen::MazeChase => maze_chase::render(frame, inner, &app.maze_chase, clock),
            Screen::DuneDash => dune_dash::render(frame, inner, &app.dune_dash, clock),
            Screen::WordLock => word_lock::render(frame, inner, &app.word_lock),
            Screen::Sudoku => sudoku::render(frame, inner, &app.sudoku),
            Screen::StarSwarm => star_swarm::render(frame, inner, &app.star_swarm, clock),
            Screen::ChickenHope => chicken_hope::render(frame, inner, &app.chicken_hope, clock),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::{
        Level,
        arrows::Arrows,
        maze_chase::{Complexity, MazeChase, Settings},
        shikaku::Shikaku,
        chess::{Outcome, Player},
        minesweeper::Minesweeper,
        pong::Side,
        snake::Snake,
        tetris::Tetris,
    };
    use ratatui::{Terminal, backend::TestBackend, buffer::Buffer};
    use std::time::{Duration, Instant};

    const SCREENS: [Screen; 18] = [
        Screen::Welcome,
        Screen::Library,
        Screen::Snake,
        Screen::TicTacToe,
        Screen::Pong,
        Screen::Tetris,
        Screen::Game2048,
        Screen::Minesweeper,
        Screen::Chess,
        Screen::SandTetris,
        Screen::Arrows,
        Screen::Shikaku,
        Screen::MazeChase,
        Screen::DuneDash,
        Screen::WordLock,
        Screen::Sudoku,
        Screen::StarSwarm,
        Screen::ChickenHope,
    ];

    fn draw(app: &App, w: u16, h: u16) -> Buffer {
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| render(f, app)).unwrap();
        t.backend().buffer().clone()
    }

    fn text(buf: &Buffer) -> String {
        buf.content().iter().map(|c| c.symbol()).collect()
    }

    /// A fresh app, and one with every game in an end or paused state.
    fn states() -> Vec<App> {
        let fresh = App::default();
        let mut ended = App { selected: 5, ..App::default() };
        ended.snake.over = true;
        ended.tetris.over = true;
        ended.pong.paused = true;
        ended.tic_tac_toe.board = ['X', 'X', 'X', 'O', 'O', ' ', ' ', ' ', ' '];
        ended.tic_tac_toe.outcome = Some('X');
        ended.game_2048.board = [[2048, 1024, 512, 256], [128, 64, 32, 16], [8, 4, 2, 16384], [0; 4]];
        ended.game_2048.won = true;
        ended.game_2048.over = true;
        ended.minesweeper.over = true;
        ended.chess.outcome = Some(Outcome::Checkmate { winner: Player::White });
        ended.sand_tetris.over = true;
        ended.arrows.lives = 0;
        ended.shikaku.won = true;
        ended.maze_chase.lives = 0;
        ended.maze_chase.over = true;
        ended.dune_dash.over = true;
        ended.word_lock.lost = true;
        ended.sudoku.board = ended.sudoku.solution;
        ended.sudoku.won = true;
        ended.star_swarm.over = true;
        ended.selected_at = Instant::now().checked_sub(Duration::from_millis(1234)).unwrap();
        vec![fresh, ended]
    }

    /// Large boards, CPU opponents, and the new-game panel open.
    fn options() -> App {
        let mut app = App { selected: 1, setup: Some(1), ..App::default() };
        app.snake = Snake::new(44, 22);
        app.tetris = Tetris::new(14, 28);
        app.minesweeper = Minesweeper::new(16, 30, 99);
        app.arrows = Arrows::new(12, 16);
        // The biggest puzzle, with a rectangle being drawn.
        app.shikaku = Shikaku::new(15, 15);
        app.shikaku.anchor = Some((2, 3));
        app.shikaku.cursor = (6, 1);
        app.maze_chase = MazeChase::new(Settings { maze: Complexity::Labyrinth, level: Level::Hard, ghosts: 8, percent: 25 });
        app.maze_chase.paused = true;
        app.dune_dash.started = true;
        app.dune_dash.paused = true;
        // A word half typed after a turned-down guess, a hard puzzle, and a
        // paused wave.
        app.word_lock.typed = "cra".into();
        app.word_lock.notice = Some("Not in the word list");
        app.sudoku = crate::games::sudoku::Sudoku::seeded(Level::Hard, 1);
        app.star_swarm.paused = true;
        app.tic_tac_toe.cpu = Some(('O', Level::Hard));
        app.pong.cpu = Some((Side::Left, Level::Easy));
        // Playing black, with the king's pawn picked up.
        app.chess.cpu = Some((Player::White, Level::Hard));
        app.chess.reset();
        app.chess.handle_key(crossterm::event::KeyCode::Enter);
        app
    }

    #[test]
    fn every_screen_renders_at_every_size() {
        let sizes = [
            (1, 1), (3, 2), (10, 5), (20, 8), (30, 10), (40, 12), (40, 14), (60, 20),
            (80, 24), (100, 30), (120, 40), (160, 50), (200, 60), (300, 80),
        ];
        let searching = |query: &str| App { search: Some(query.into()), selected: 3, ..App::default() };
        for mut app in states().into_iter().chain([options(), searching("t"), searching("zzz")]) {
            for screen in SCREENS {
                app.screen = screen;
                for (w, h) in sizes {
                    app.library_cols = library_columns(Size::new(w, h), app.shown().len());
                    draw(&app, w, h);
                }
            }
        }
    }

    /// Sand Tetris, Maze Chase, Dune Dash, Star Swarm and Chicken Hope are the exceptions,
    /// and need 80×24: the Sand Tetris well is 40 grains (20 rows) tall, as
    /// sand needs the height, the maze is 21×14 tiles of 3×3 pixels, with its
    /// legend, the dunes show 76 units of the way ahead, and the swarm's
    /// field is 76×44 pixels.
    #[test]
    fn every_screen_fits_down_to_40x14() {
        for mut app in states() {
            for screen in SCREENS {
                app.screen = screen;
                let big = matches!(screen, Screen::SandTetris | Screen::MazeChase | Screen::DuneDash | Screen::StarSwarm | Screen::ChickenHope);
                let sizes: &[(u16, u16)] = if big { &[(80, 24)] } else { &[(40, 14), (80, 24)] };
                for &(w, h) in sizes {
                    assert!(
                        !text(&draw(&app, w, h)).contains("too small"),
                        "a screen does not fit {w}x{h}"
                    );
                }
            }
        }
    }

    #[test]
    fn every_sand_well_width_fits_80x24() {
        let mut app = App { screen: Screen::SandTetris, ..App::default() };
        for pick in 0..4 {
            let (w, h) = crate::setup::sand_size(pick);
            app.sand_tetris = crate::games::sand_tetris::SandTetris::new(w, h);
            assert!(!text(&draw(&app, 80, 24)).contains("too small"), "{w} grains wide");
        }
    }

    #[test]
    fn full_screen_boards_fit_their_terminal() {
        for (w, h) in [(40, 14), (80, 24), (120, 40), (200, 60), (301, 81)] {
            let term = Size::new(w, h);
            let mut app = App::default();
            let (sw, sh) = snake_full_screen(term);
            app.snake = Snake::new(sw, sh);
            let (rows, cols, mines) = minesweeper_full_screen(term);
            app.minesweeper = Minesweeper::new(rows, cols, mines);
            let (rows, cols) = arrows_full_screen(term);
            app.arrows = Arrows::new(rows, cols);
            for screen in [Screen::Snake, Screen::Minesweeper, Screen::Arrows] {
                app.screen = screen;
                assert!(!text(&draw(&app, w, h)).contains("too small"), "{screen:?} at {w}x{h}");
            }
            // Every well width fits at full-screen height.
            app.screen = Screen::Tetris;
            for width in 0..4 {
                let (tw, th) = crate::setup::tetris_size([width, 3, 0, 0], term);
                app.tetris = Tetris::new(tw, th);
                assert!(!text(&draw(&app, w, h)).contains("too small"), "{tw}x{th} Tetris at {w}x{h}");
            }
        }
    }

    #[test]
    fn the_new_game_panel_shows_the_choices() {
        let mut app = App { screen: Screen::Library, setup: Some(0), ..App::default() };
        for (game, expect) in [
            (0, "Classic · 30×16"),
            (1, "CPU · you are X"),
            (2, "CPU level"),
            (3, "Classic · 20 rows"),
            (5, "9×9"),
            (6, "CPU · you play White"),
            (7, "Classic · 10 columns"),
            (8, "Classic · 8×8"),
            (9, "Classic · 7×7"),
            (10, "Classic · arcade style"),
            (13, "Medium"),
        ] {
            app.selected = game;
            for (w, h) in [(40, 14), (80, 24)] {
                let screen = text(&draw(&app, w, h));
                assert!(screen.contains("NEW GAME"), "chrome names the panel at {w}x{h}");
                assert!(screen.contains(expect), "{expect:?} missing for game {game} at {w}x{h}");
            }
        }
    }

    #[test]
    fn tiny_terminals_ask_to_be_resized() {
        let app = App { screen: Screen::Tetris, ..App::default() };
        assert!(text(&draw(&app, 12, 10)).contains("too small"));
    }
}
