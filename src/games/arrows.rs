//! Arrows: every cell holds an arrow. Pick one and it flies off the grid the
//! way it points, as long as no other arrow is in its path; picking a blocked
//! one costs a life. Clear the board to win. Every board can be cleared, and
//! since arrows only ever leave, the order you clear them in never matters.

use std::time::{SystemTime, UNIX_EPOCH};

use crossterm::event::KeyCode;

/// Lives at the start of each board.
pub const LIVES: u8 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    /// The change in row and column for one step this way.
    pub fn step(self) -> (isize, isize) {
        match self {
            Dir::Up => (-1, 0),
            Dir::Down => (1, 0),
            Dir::Left => (0, -1),
            Dir::Right => (0, 1),
        }
    }
}

pub struct Arrows {
    pub rows: usize,
    pub cols: usize,
    /// The arrow in each cell; `None` once it has flown off.
    pub grid: Vec<Vec<Option<Dir>>>,
    pub cursor: (usize, usize),
    pub lives: u8,
    pub won: bool,
    seed: u64,
}

impl Default for Arrows {
    fn default() -> Self {
        Self::new(8, 8)
    }
}

impl Arrows {
    /// A new random `rows`×`cols` board.
    pub fn new(rows: usize, cols: usize) -> Self {
        let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
        Self::seeded(rows, cols, seed)
    }

    /// The board `seed` makes.
    pub fn seeded(rows: usize, cols: usize, seed: u64) -> Self {
        let mut game = Self {
            rows,
            cols,
            grid: vec![vec![None; cols]; rows],
            cursor: (0, 0),
            lives: LIVES,
            won: false,
            seed: seed | 1,
        };
        game.generate();
        game
    }

    /// A fresh board of the same size.
    pub fn reset(&mut self) {
        *self = Self::new(self.rows, self.cols);
    }

    pub fn lost(&self) -> bool {
        self.lives == 0
    }

    /// Arrow keys (or WASD/HJKL) move the cursor; Enter or space fires the
    /// arrow under it.
    pub fn handle_key(&mut self, key: KeyCode) {
        if key == KeyCode::Char('r') {
            return self.reset();
        }
        if self.won || self.lost() {
            return;
        }
        let (r, c) = self.cursor;
        match key {
            KeyCode::Up | KeyCode::Char('w' | 'k') => self.cursor.0 = r.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('s' | 'j') => self.cursor.0 = (r + 1).min(self.rows - 1),
            KeyCode::Left | KeyCode::Char('a' | 'h') => self.cursor.1 = c.saturating_sub(1),
            KeyCode::Right | KeyCode::Char('d' | 'l') => self.cursor.1 = (c + 1).min(self.cols - 1),
            KeyCode::Enter | KeyCode::Char(' ') => self.fire(self.cursor),
            _ => {}
        }
    }

    /// The nearest arrow in the path of the one at `cell`. `None` when its
    /// path is clear, or when `cell` is empty.
    pub fn blocker(&self, (r, c): (usize, usize)) -> Option<(usize, usize)> {
        let (dr, dc) = self.grid[r][c]?.step();
        let mut at = (r, c);
        loop {
            at = (at.0.checked_add_signed(dr)?, at.1.checked_add_signed(dc)?);
            if at.0 >= self.rows || at.1 >= self.cols {
                return None;
            }
            if self.grid[at.0][at.1].is_some() {
                return Some(at);
            }
        }
    }

    /// Send the arrow at `cell` off the grid, or lose a life if another
    /// arrow is in its way. An empty cell does nothing.
    pub fn fire(&mut self, (r, c): (usize, usize)) {
        if self.won || self.lost() || self.grid[r][c].is_none() {
            return;
        }
        if self.blocker((r, c)).is_some() {
            self.lives -= 1;
        } else {
            self.grid[r][c] = None;
            self.won = self.grid.iter().flatten().all(Option::is_none);
        }
    }

    /// Fill the cells in an order the arrows could leave in: each new arrow
    /// points to the edge past only arrows placed before it. The cells that
    /// can do that are the first and last empty ones in each row and column.
    fn generate(&mut self) {
        let (rows, cols) = (self.rows, self.cols);
        for _ in 0..rows * cols {
            let empty = |&(r, c): &(usize, usize)| self.grid[r][c].is_none();
            let mut options = Vec::new();
            for c in 0..cols {
                let mut line = (0..rows).map(|r| (r, c)).filter(empty);
                if let Some(first) = line.next() {
                    options.push((first, Dir::Up));
                    options.push((line.next_back().unwrap_or(first), Dir::Down));
                }
            }
            for r in 0..rows {
                let mut line = (0..cols).map(|c| (r, c)).filter(empty);
                if let Some(first) = line.next() {
                    options.push((first, Dir::Left));
                    options.push((line.next_back().unwrap_or(first), Dir::Right));
                }
            }
            let ((r, c), dir) = options[self.random() % options.len()];
            self.grid[r][c] = Some(dir);
        }
    }

    fn random(&mut self) -> usize {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A board drawn with `^ v < >` for arrows and `.` for empty cells.
    fn board(lines: &[&str]) -> Arrows {
        let mut g = Arrows::seeded(lines.len(), lines[0].len(), 1);
        g.grid = lines
            .iter()
            .map(|line| {
                line.chars()
                    .map(|ch| match ch {
                        '^' => Some(Dir::Up),
                        'v' => Some(Dir::Down),
                        '<' => Some(Dir::Left),
                        '>' => Some(Dir::Right),
                        _ => None,
                    })
                    .collect()
            })
            .collect();
        g
    }

    fn free_arrow(g: &Arrows) -> Option<(usize, usize)> {
        (0..g.rows)
            .flat_map(|r| (0..g.cols).map(move |c| (r, c)))
            .find(|&(r, c)| g.grid[r][c].is_some() && g.blocker((r, c)).is_none())
    }

    #[test]
    fn boards_are_full_and_can_be_cleared() {
        for (rows, cols) in [(1, 1), (2, 5), (5, 5), (8, 8), (10, 16), (30, 40)] {
            for seed in [1, 2, 3, 42, 12_345] {
                let mut g = Arrows::seeded(rows, cols, seed);
                assert!(g.grid.iter().flatten().all(Option::is_some), "{rows}x{cols} seed {seed}: full");
                while let Some(cell) = free_arrow(&g) {
                    g.cursor = cell;
                    g.handle_key(KeyCode::Enter);
                }
                assert!(g.won, "{rows}x{cols} seed {seed}: cleared");
                assert_eq!(g.lives, LIVES);
            }
        }
    }

    #[test]
    fn an_arrow_needs_a_clear_path() {
        let mut g = board(&[
            ">.v", //
            "...",
            ".^.",
        ]);
        assert_eq!(g.blocker((0, 0)), Some((0, 2)));
        assert_eq!(g.blocker((0, 2)), None);
        assert_eq!(g.blocker((2, 1)), None);

        g.fire((0, 0));
        assert_eq!((g.grid[0][0], g.lives), (Some(Dir::Right), LIVES - 1), "blocked: stays, costs a life");
        g.fire((1, 1));
        assert_eq!(g.lives, LIVES - 1, "an empty cell does nothing");
        g.fire((0, 2));
        g.fire((0, 0));
        assert_eq!((g.grid[0][2], g.grid[0][0]), (None, None), "both flew off");
        assert!(!g.won);
        g.fire((2, 1));
        assert!(g.won);
    }

    #[test]
    fn the_last_life_ends_the_game() {
        let mut g = board(&[">v"]);
        for _ in 0..LIVES {
            g.fire((0, 0));
        }
        assert!(g.lost());
        g.fire((0, 1));
        assert_eq!(g.grid[0][1], Some(Dir::Down), "nothing moves once lost");
        g.handle_key(KeyCode::Char('r'));
        assert_eq!((g.lives, g.won), (LIVES, false));
    }

    #[test]
    fn the_cursor_stays_on_the_grid() {
        let mut g = Arrows::seeded(5, 7, 4);
        for _ in 0..10 {
            g.handle_key(KeyCode::Up);
            g.handle_key(KeyCode::Left);
        }
        assert_eq!(g.cursor, (0, 0));
        for _ in 0..10 {
            g.handle_key(KeyCode::Down);
            g.handle_key(KeyCode::Right);
        }
        assert_eq!(g.cursor, (4, 6));
    }

    #[test]
    fn restart_deals_a_new_board_of_the_same_size() {
        let mut g = Arrows::seeded(6, 9, 4);
        g.fire(free_arrow(&g).unwrap());
        g.handle_key(KeyCode::Char('r'));
        assert_eq!((g.rows, g.cols), (6, 9));
        assert!(g.grid.iter().flatten().all(Option::is_some));
    }
}
