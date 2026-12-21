use std::time::{SystemTime, UNIX_EPOCH};

use crossterm::event::KeyCode;

pub const SIZE: usize = 9;
pub const MINES: usize = 10;

#[derive(Clone, Copy, Default)]
pub struct Cell {
    pub mine: bool,
    pub revealed: bool,
    pub flagged: bool,
    pub adjacent: u8,
}

#[derive(Default)]
pub struct Minesweeper {
    pub board: [[Cell; SIZE]; SIZE],
    pub cursor: (usize, usize),
    pub over: bool,
    pub won: bool,
    placed: bool,
}

fn neighbors(row: usize, col: usize) -> impl Iterator<Item = (usize, usize)> {
    (row.saturating_sub(1)..=(row + 1).min(SIZE - 1))
        .flat_map(move |r| (col.saturating_sub(1)..=(col + 1).min(SIZE - 1)).map(move |c| (r, c)))
        .filter(move |&p| p != (row, col))
}

impl Minesweeper {
    pub fn reset(&mut self) {
        *self = Self::default();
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
            KeyCode::Down | KeyCode::Char('s' | 'j') => self.cursor.0 = (row + 1).min(SIZE - 1),
            KeyCode::Left | KeyCode::Char('a' | 'h') => self.cursor.1 = col.saturating_sub(1),
            KeyCode::Right | KeyCode::Char('d' | 'l') => self.cursor.1 = (col + 1).min(SIZE - 1),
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
                stack.extend(neighbors(r, c));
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
        while count < MINES {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let n = (seed % (SIZE * SIZE) as u64) as usize;
            let (r, c) = (n / SIZE, n % SIZE);
            if self.board[r][c].mine || (r.abs_diff(row) <= 1 && c.abs_diff(col) <= 1) {
                continue;
            }
            self.board[r][c].mine = true;
            count += 1;
            for (nr, nc) in neighbors(r, c) {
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
        assert_eq!(game.board.iter().flatten().filter(|c| c.mine).count(), MINES);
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
        for (r, c) in neighbors(0, 0) {
            game.board[r][c].adjacent = 1;
        }
        game.cursor = (8, 8);
        game.handle_key(KeyCode::Enter);
        assert!(game.won);
    }
}
