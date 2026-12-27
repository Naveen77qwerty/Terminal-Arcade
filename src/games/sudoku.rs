//! Sudoku: fill the grid so that every row, column and 3×3 box holds each
//! digit from 1 to 9 once. Every puzzle is generated fresh and has exactly
//! one solution.

use std::time::{SystemTime, UNIX_EPOCH};

use crossterm::event::KeyCode;

use super::Level;

/// Digits by row and column, 0 for an empty cell.
pub type Grid = [[u8; 9]; 9];

/// How many clues a puzzle keeps at each level. Clues are only taken away
/// while the solution stays unique, so a hard puzzle may keep a few more.
fn clues(level: Level) -> usize {
    match level {
        Level::Easy => 40,
        Level::Normal => 32,
        Level::Hard => 25,
    }
}

pub struct Sudoku {
    pub board: Grid,
    /// The clues, which cannot be changed.
    pub given: [[bool; 9]; 9],
    pub solution: Grid,
    /// Row and column.
    pub cursor: (usize, usize),
    pub level: Level,
    pub won: bool,
}

impl Default for Sudoku {
    fn default() -> Self {
        Self::new(Level::Normal)
    }
}

impl Sudoku {
    pub fn new(level: Level) -> Self {
        let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
        Self::seeded(level, seed)
    }

    /// The puzzle `seed` makes: a random full grid, then its cells emptied
    /// in a random order, keeping each that leaves a second solution.
    pub fn seeded(level: Level, seed: u64) -> Self {
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut solution = [[0; 9]; 9];
        fill(&mut solution, &mut rng);
        let mut board = solution;
        let mut cells: Vec<(usize, usize)> = (0..81).map(|i| (i / 9, i % 9)).collect();
        rng.shuffle(&mut cells);
        let mut kept = 81;
        for (r, c) in cells {
            if kept == clues(level) {
                break;
            }
            board[r][c] = 0;
            if solutions(&mut board.clone(), 2) == 1 {
                kept -= 1;
            } else {
                board[r][c] = solution[r][c];
            }
        }
        let given = board.map(|row| row.map(|d| d != 0));
        Self { board, given, solution, cursor: (4, 4), level, won: false }
    }

    /// A new puzzle at the same level.
    pub fn reset(&mut self) {
        *self = Self::new(self.level);
    }

    /// Empty cells left.
    pub fn left(&self) -> usize {
        self.board.iter().flatten().filter(|&&d| d == 0).count()
    }

    /// Whether the digit at (`r`, `c`) is also in its row, column or box.
    pub fn conflict(&self, r: usize, c: usize) -> bool {
        let d = self.board[r][c];
        d != 0 && peers(r, c).any(|(pr, pc)| self.board[pr][pc] == d)
    }

    pub fn handle_key(&mut self, key: KeyCode) {
        let (r, c) = self.cursor;
        match key {
            KeyCode::Up | KeyCode::Char('w' | 'k') => self.cursor.0 = (r + 8) % 9,
            KeyCode::Down | KeyCode::Char('s' | 'j') => self.cursor.0 = (r + 1) % 9,
            KeyCode::Left | KeyCode::Char('a' | 'h') => self.cursor.1 = (c + 8) % 9,
            KeyCode::Right | KeyCode::Char('d' | 'l') => self.cursor.1 = (c + 1) % 9,
            KeyCode::Char('r') => self.reset(),
            _ if self.won || self.given[r][c] => {}
            KeyCode::Char(d @ '1'..='9') => self.board[r][c] = d as u8 - b'0',
            KeyCode::Char('0' | 'x' | ' ') | KeyCode::Backspace | KeyCode::Delete => self.board[r][c] = 0,
            _ => {}
        }
        // With one solution, a full grid without conflicts is that solution.
        self.won = self.board == self.solution;
    }
}

/// The other cells in the row, column and box of (`r`, `c`).
fn peers(r: usize, c: usize) -> impl Iterator<Item = (usize, usize)> {
    let (br, bc) = (r / 3 * 3, c / 3 * 3);
    (0..9)
        .map(move |i| (r, i))
        .chain((0..9).map(move |i| (i, c)))
        .chain((0..9).map(move |i| (br + i / 3, bc + i % 3)))
        .filter(move |&p| p != (r, c))
}

/// The digits that could go at (`r`, `c`), as bits 1 to 9.
fn candidates(g: &Grid, r: usize, c: usize) -> u16 {
    let used = peers(r, c).fold(0u16, |m, (pr, pc)| m | 1 << g[pr][pc]);
    !used & 0b11_1111_1110
}

/// The empty cell with the fewest candidates, and those candidates; `None`
/// when the grid is full.
fn tightest(g: &Grid) -> Option<(usize, usize, u16)> {
    let mut best: Option<(usize, usize, u16)> = None;
    for r in 0..9 {
        for c in 0..9 {
            if g[r][c] == 0 {
                let m = candidates(g, r, c);
                if best.is_none_or(|(_, _, b)| m.count_ones() < b.count_ones()) {
                    best = Some((r, c, m));
                }
                if m.count_ones() <= 1 {
                    return best;
                }
            }
        }
    }
    best
}

/// How many ways the grid can be finished, counting no further than `limit`.
fn solutions(g: &mut Grid, limit: usize) -> usize {
    let Some((r, c, m)) = tightest(g) else {
        return 1;
    };
    let mut found = 0;
    for d in 1..=9 {
        if m >> d & 1 == 1 {
            g[r][c] = d;
            found += solutions(g, limit - found);
            g[r][c] = 0;
            if found >= limit {
                break;
            }
        }
    }
    found
}

/// Fill the empty cells with a random valid finish; whether there was one.
fn fill(g: &mut Grid, rng: &mut Rng) -> bool {
    let Some((r, c, m)) = tightest(g) else {
        return true;
    };
    let mut digits: Vec<u8> = (1..=9).filter(|d| m >> d & 1 == 1).collect();
    rng.shuffle(&mut digits);
    for d in digits {
        g[r][c] = d;
        if fill(g, rng) {
            return true;
        }
    }
    g[r][c] = 0;
    false
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn shuffle<T>(&mut self, items: &mut [T]) {
        for k in (1..items.len()).rev() {
            let r = (self.next() % (k as u64 + 1)) as usize;
            items.swap(k, r);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid(g: &Grid) -> bool {
        (0..81).all(|i| {
            let (r, c) = (i / 9, i % 9);
            g[r][c] != 0 && peers(r, c).all(|(pr, pc)| g[pr][pc] != g[r][c])
        })
    }

    #[test]
    fn puzzles_have_one_solution_and_the_clues_for_their_level() {
        for (level, most) in [(Level::Easy, 40), (Level::Normal, 32), (Level::Hard, 30)] {
            for seed in 1..=4 {
                let g = Sudoku::seeded(level, seed);
                assert!(valid(&g.solution));
                let clues = 81 - g.left();
                assert!(clues <= most && clues >= 24, "{level:?} seed {seed}: {clues} clues");
                assert_eq!(solutions(&mut g.board.clone(), 2), 1);
                for (r, c) in (0..81).map(|i| (i / 9, i % 9)) {
                    assert_eq!(g.given[r][c], g.board[r][c] != 0);
                    if g.given[r][c] {
                        assert_eq!(g.board[r][c], g.solution[r][c]);
                    }
                }
            }
        }
        assert_ne!(Sudoku::seeded(Level::Easy, 1).solution, Sudoku::seeded(Level::Easy, 2).solution);
    }

    #[test]
    fn the_cursor_moves_and_wraps() {
        let mut g = Sudoku::seeded(Level::Easy, 1);
        g.handle_key(KeyCode::Up);
        g.handle_key(KeyCode::Char('l'));
        assert_eq!(g.cursor, (3, 5));
        g.cursor = (0, 8);
        g.handle_key(KeyCode::Up);
        g.handle_key(KeyCode::Right);
        assert_eq!(g.cursor, (8, 0));
    }

    #[test]
    fn digits_go_in_empty_cells_only() {
        let mut g = Sudoku::seeded(Level::Normal, 3);
        let given = (0..81).map(|i| (i / 9, i % 9)).find(|&(r, c)| g.given[r][c]).unwrap();
        let empty = (0..81).map(|i| (i / 9, i % 9)).find(|&(r, c)| !g.given[r][c]).unwrap();
        g.cursor = given;
        let clue = g.board[given.0][given.1];
        g.handle_key(KeyCode::Char(if clue == 9 { '1' } else { '9' }));
        g.handle_key(KeyCode::Backspace);
        assert_eq!(g.board[given.0][given.1], clue, "clues stay");
        g.cursor = empty;
        g.handle_key(KeyCode::Char('7'));
        assert_eq!(g.board[empty.0][empty.1], 7);
        g.handle_key(KeyCode::Char('x'));
        assert_eq!(g.board[empty.0][empty.1], 0);
    }

    #[test]
    fn conflicts_show_in_rows_columns_and_boxes() {
        let mut g = Sudoku::seeded(Level::Easy, 5);
        let (r, c) = (0..81).map(|i| (i / 9, i % 9)).find(|&(r, c)| !g.given[r][c]).unwrap();
        // A digit already in the row clashes with it.
        let (pr, pc) = peers(r, c).find(|&(pr, pc)| pr == r && g.given[pr][pc]).unwrap();
        g.board[r][c] = g.board[pr][pc];
        assert!(g.conflict(r, c) && g.conflict(pr, pc));
        g.board[r][c] = g.solution[r][c];
        assert!(!g.conflict(r, c) && !g.conflict(pr, pc));
    }

    #[test]
    fn filling_in_the_solution_wins() {
        let mut g = Sudoku::seeded(Level::Hard, 2);
        let empties: Vec<_> = (0..81).map(|i| (i / 9, i % 9)).filter(|&(r, c)| !g.given[r][c]).collect();
        for &(r, c) in &empties {
            assert!(!g.won);
            g.cursor = (r, c);
            g.handle_key(KeyCode::Char((b'0' + g.solution[r][c]) as char));
        }
        assert!(g.won);
        let (r, c) = empties[0];
        g.cursor = (r, c);
        g.handle_key(KeyCode::Backspace);
        assert!(g.won && g.board[r][c] != 0, "a solved grid stays solved");
        g.handle_key(KeyCode::Char('r'));
        assert!(!g.won && g.left() > 0 && g.level == Level::Hard, "r deals a new puzzle");
    }
}
