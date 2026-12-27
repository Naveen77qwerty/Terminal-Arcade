use std::time::{Duration, Instant};

use ratatui::layout::Size;

use crate::setup::DEFAULT_PICKS;
use crate::games::{arrows::Arrows, chess::Chess, chicken_hope::ChickenHope, dune_dash::DuneDash, game_2048::Game2048, maze_chase::MazeChase, minesweeper::Minesweeper, pong::Pong, sand_tetris::SandTetris, shikaku::Shikaku, snake::Snake, star_swarm::StarSwarm, sudoku::Sudoku, tetris::Tetris, tic_tac_toe::TicTacToe, word_lock::WordLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Welcome,
    Library,
    TicTacToe,
    Tetris,
    Pong,
    Snake,
    Game2048,
    Minesweeper,
    Chess,
    SandTetris,
    Arrows,
    Shikaku,
    MazeChase,
    DuneDash,
    WordLock,
    Sudoku,
    StarSwarm,
    ChickenHope,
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
    pub chess: Chess,
    pub sand_tetris: SandTetris,
    pub arrows: Arrows,
    pub shikaku: Shikaku,
    pub maze_chase: MazeChase,
    pub dune_dash: DuneDash,
    pub word_lock: WordLock,
    pub sudoku: Sudoku,
    pub star_swarm: StarSwarm,
    pub chicken_hope: ChickenHope,
    pub last_drop: Instant,
    /// When the app started; the clock for small screen animations.
    pub started: Instant,
    /// When the current library card was selected; drives its animation.
    pub selected_at: Instant,
    /// Columns the library grid shows at the current terminal width.
    pub library_cols: usize,
    /// The focused row of the new-game panel, while it is open over the library.
    pub setup: Option<usize>,
    /// The name being searched for in the library, while searching.
    pub search: Option<String>,
    /// Each game's new-game choices, remembered while the app runs.
    pub picks: [[usize; 4]; 16],
    /// The terminal size, which full-screen boards are measured against.
    pub term: Size,
}

pub const GAMES: [&str; 16] = [
    "Snake",
    "Tic-Tac-Toe",
    "Pong",
    "Tetris",
    "2048",
    "Minesweeper",
    "Chess",
    "Sand Tetris",
    "Arrows",
    "Shikaku",
    "Maze Chase",
    "Dune Dash",
    "Word Lock",
    "Sudoku",
    "Star Swarm",
    "Chicken Hope",
];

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
            chess: Chess::default(),
            sand_tetris: SandTetris::default(),
            arrows: Arrows::default(),
            shikaku: Shikaku::default(),
            maze_chase: MazeChase::default(),
            dune_dash: DuneDash::default(),
            word_lock: WordLock::default(),
            sudoku: Sudoku::default(),
            star_swarm: StarSwarm::default(),
            chicken_hope: ChickenHope::default(),
            last_drop: Instant::now(),
            started: Instant::now(),
            selected_at: Instant::now(),
            library_cols: 3,
            setup: None,
            search: None,
            picks: DEFAULT_PICKS,
            term: Size::new(80, 24),
        }
    }
}

impl App {
    /// The games the library shows, in order: those whose name contains the
    /// search, ignoring case, or every game when not searching.
    pub fn shown(&self) -> Vec<usize> {
        let query = self.search.as_deref().unwrap_or("").trim().to_lowercase();
        (0..GAMES.len()).filter(|&i| GAMES[i].to_lowercase().contains(&query)).collect()
    }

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
        // The CPU takes a moment over its move so it reads as a turn.
        if self.screen == Screen::TicTacToe
            && self.tic_tac_toe.cpu_to_move()
            && self.last_drop.elapsed() >= Duration::from_millis(450)
        {
            self.tic_tac_toe.cpu_move();
            self.last_drop = Instant::now();
        }
        // As in Tic-Tac-Toe, the CPU waits a moment before its move.
        if self.screen == Screen::Chess
            && self.chess.cpu_to_move()
            && self.last_drop.elapsed() >= Duration::from_millis(400)
        {
            self.chess.cpu_move();
            self.last_drop = Instant::now();
        }
        if self.screen == Screen::SandTetris {
            let dt = self.last_drop.elapsed().as_secs_f32().min(0.1);
            self.sand_tetris.update(dt);
            self.last_drop = Instant::now();
        }
        if self.screen == Screen::MazeChase {
            let dt = self.last_drop.elapsed().as_secs_f32().min(0.1);
            self.maze_chase.update(dt);
            self.last_drop = Instant::now();
        }
        if self.screen == Screen::DuneDash {
            let dt = self.last_drop.elapsed().as_secs_f32().min(0.1);
            self.dune_dash.update(dt);
            self.last_drop = Instant::now();
        }
        if self.screen == Screen::StarSwarm {
            let dt = self.last_drop.elapsed().as_secs_f32().min(0.1);
            self.star_swarm.update(dt);
            self.last_drop = Instant::now();
        }
        if self.screen == Screen::ChickenHope {
            let dt = self.last_drop.elapsed().as_secs_f32().min(0.1);
            self.chicken_hope.update(dt);
            self.last_drop = Instant::now();
        }
        if self.screen == Screen::Snake && self.last_drop.elapsed() >= Duration::from_millis(150) { self.snake.step(); self.last_drop = Instant::now(); }
    }
}
