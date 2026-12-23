use std::time::{SystemTime, UNIX_EPOCH};

use crossterm::event::KeyCode;


#[derive(Clone, Copy, Default)]
pub struct Cell {
    pub mine: bool,
    pub revealed: bool,
    pub flagged: bool,
    pub adjacent: u8,
}

pub struct Minesweeper {
    pub rows: usize,
    pub cols: usize,
    pub mines: usize,
    pub board: Vec<Vec<Cell>>,
    pub cursor: (usize, usize),
    pub over: bool,
    pub won: bool,
    placed: bool,
}

/// The beginner field: 9×9 with 10 mines.
impl Default for Minesweeper {
    fn default() -> Self {
        Self::new(9, 9, 10)
    }
}

fn neighbors(
    (rows, cols): (usize, usize),
    row: usize,
    col: usize,
) -> impl Iterator<Item = (usize, usize)> {
    (row.saturating_sub(1)..=(row + 1).min(rows - 1))
        .flat_map(move |r| (col.saturating_sub(1)..=(col + 1).min(cols - 1)).map(move |c| (r, c)))
        .filter(move |&p| p != (row, col))
}

impl Minesweeper {
    /// A new `rows`×`cols` field. Mines are capped so the first reveal and its
    /// neighbours can always be safe.
    pub fn new(rows: usize, cols: usize, mines: usize) -> Self {
        Self {
            rows,
            cols,
            mines: mines.min(rows * cols - 9),
            board: vec![vec![Cell::default(); cols]; rows],
            cursor: (0, 0),
            over: false,
            won: false,
            placed: false,
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new(self.rows, self.cols, self.mines);
    }

    pub fn flags(&self) -> usize {
        self.board.iter().flatten().filter(|c| c.flagged).count()
    }

    pub fn handle_key(&mut self, key: KeyCode) {
        if key == KeyCode::Char('r') {
            return self.reset();
        }
        if self.over || self.won {
            return;
        }
        let (row, col) = self.cursor;
        match key {
            KeyCode::Up | KeyCode::Char('w' | 'k') => self.cursor.0 = row.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('s' | 'j') => self.cursor.0 = (row + 1).min(self.rows - 1),
            KeyCode::Left | KeyCode::Char('a' | 'h') => self.cursor.1 = col.saturating_sub(1),
            KeyCode::Right | KeyCode::Char('d' | 'l') => self.cursor.1 = (col + 1).min(self.cols - 1),
            KeyCode::Char('f') if !self.board[row][col].revealed => {
                self.board[row][col].flagged ^= true;
            }
            KeyCode::Enter | KeyCode::Char(' ') => self.reveal(row, col),
            _ => {}
        }
    }

    fn reveal(&mut self, row: usize, col: usize) {
        if self.board[row][col].flagged {
            return;
        }
        if !self.placed {
            self.place_mines(row, col);
        }
        if self.board[row][col].mine {
            self.over = true;
            for cell in self.board.iter_mut().flatten() {
                cell.revealed |= cell.mine;
            }
            return;
        }
        let mut stack = vec![(row, col)];
        while let Some((r, c)) = stack.pop() {
            let cell = &mut self.board[r][c];
            if cell.revealed || cell.flagged {
                continue;
            }
            cell.revealed = true;
            if cell.adjacent == 0 {
                stack.extend(neighbors((self.rows, self.cols), r, c));
            }
        }
        self.won = self.board.iter().flatten().all(|c| c.mine || c.revealed);
    }

    /// Mines are placed on the first reveal, so that square and its neighbors are always safe.
    fn place_mines(&mut self, row: usize, col: usize) {
        let mut seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(1, |d| d.as_nanos() as u64)
            | 1;
        let mut count = 0;
        while count < self.mines {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let n = (seed % (self.rows * self.cols) as u64) as usize;
            let (r, c) = (n / self.cols, n % self.cols);
            if self.board[r][c].mine || (r.abs_diff(row) <= 1 && c.abs_diff(col) <= 1) {
                continue;
            }
            self.board[r][c].mine = true;
            count += 1;
            for (nr, nc) in neighbors((self.rows, self.cols), r, c) {
                self.board[nr][nc].adjacent += 1;
            }
        }
        self.placed = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_reveal_is_safe_and_opens_an_area() {
        let mut game = Minesweeper::default();
        game.handle_key(KeyCode::Enter);
        assert!(!game.over);
        assert!(game.board[0][0].revealed && game.board[1][1].revealed);
        assert_eq!(game.board.iter().flatten().filter(|c| c.mine).count(), 10);
    }

    #[test]
    fn custom_fields_get_their_size_and_mine_count() {
        for (rows, cols, mines) in [(16, 16, 40), (16, 30, 99), (5, 7, 100)] {
            let mut game = Minesweeper::new(rows, cols, mines);
            game.cursor = (rows - 1, cols - 1);
            game.handle_key(KeyCode::Enter);
            assert!(!game.over);
            let placed = game.board.iter().flatten().filter(|c| c.mine).count();
            assert_eq!(placed, mines.min(rows * cols - 9), "{rows}x{cols}");
            game.reset();
            assert_eq!((game.rows, game.cols, game.board[0].len()), (rows, cols, cols));
        }
    }

    #[test]
    fn flag_blocks_reveal_and_mine_ends_game() {
        let mut game = Minesweeper {
            placed: true,
            ..Default::default()
        };
        game.board[0][0].mine = true;
        game.handle_key(KeyCode::Char('f'));
        game.handle_key(KeyCode::Enter);
        assert!(!game.over);
        game.handle_key(KeyCode::Char('f'));
        game.handle_key(KeyCode::Enter);
        assert!(game.over);
    }

    #[test]
    fn revealing_every_safe_square_wins() {
        let mut game = Minesweeper {
            placed: true,
            ..Default::default()
        };
        game.board[0][0].mine = true;
        for (r, c) in neighbors((9, 9), 0, 0) {
            game.board[r][c].adjacent = 1;
        }
        game.cursor = (8, 8);
        game.handle_key(KeyCode::Enter);
        assert!(game.won);
    }
}
