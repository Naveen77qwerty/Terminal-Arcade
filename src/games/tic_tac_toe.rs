use crossterm::event::KeyCode;

pub struct TicTacToe {
    pub board: [char; 9],
    pub turn: char,
    pub outcome: Option<char>,
}

impl Default for TicTacToe {
    fn default() -> Self {
        Self {
            board: [' '; 9],
            turn: 'X',
            outcome: None,
        }
    }
}

impl TicTacToe {
    pub fn reset(&mut self) {
        self.board = [' '; 9];
        self.turn = 'X';
        self.outcome = None;
    }
    pub fn handle_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('r') => self.reset(),
            KeyCode::Char(c @ '1'..='9') => self.play(c as usize - '1' as usize),
            _ => {}
        }
    }
    pub fn play(&mut self, index: usize) {
        if self.outcome.is_some() || index >= 9 || self.board[index] != ' ' {
            return;
        }
        if self.turn == '\0' {
            self.turn = 'X';
        }
        self.board[index] = self.turn;
        self.outcome = outcome(&self.board);
        if self.outcome.is_none() {
            self.turn = if self.turn == 'X' { 'O' } else { 'X' };
        }
    }
}
const LINES: [[usize; 3]; 8] = [
    [0, 1, 2],
    [3, 4, 5],
    [6, 7, 8],
    [0, 3, 6],
    [1, 4, 7],
    [2, 5, 8],
    [0, 4, 8],
    [2, 4, 6],
];

/// The three squares of a completed line, if there is one.
pub fn winning_line(board: &[char; 9]) -> Option<[usize; 3]> {
    LINES
        .into_iter()
        .find(|&[a, b, c]| board[a] != ' ' && board[a] == board[b] && board[b] == board[c])
}

pub fn outcome(board: &[char; 9]) -> Option<char> {
    if let Some([a, _, _]) = winning_line(board) {
        return Some(board[a]);
    }
    if board.iter().all(|c| *c != ' ') {
        Some('D')
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_occupied_square_and_detects_win() {
        let mut game = TicTacToe::default();
        game.play(0);
        game.play(0);
        game.play(3);
        game.play(1);
        game.play(4);
        game.play(2);
        assert_eq!(game.board[0], 'X');
        assert_eq!(game.outcome, Some('X'));
    }

    #[test]
    fn detects_draw() {
        let board = ['X', 'O', 'X', 'X', 'O', 'O', 'O', 'X', 'X'];
        assert_eq!(outcome(&board), Some('D'));
    }
}
