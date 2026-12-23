use std::time::{SystemTime, UNIX_EPOCH};

use crossterm::event::KeyCode;

use super::Level;

#[derive(Clone)]
pub struct TicTacToe {
    pub board: [char; 9],
    pub turn: char,
    pub outcome: Option<char>,
    /// The mark the CPU plays and how well, or `None` for two players.
    pub cpu: Option<(char, Level)>,
    seed: u64,
}

impl Default for TicTacToe {
    fn default() -> Self {
        Self {
            board: [' '; 9],
            turn: 'X',
            outcome: None,
            cpu: None,
            seed: SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64) | 1,
        }
    }
}

impl TicTacToe {
    /// Clear the board; the opponent setting is kept.
    pub fn reset(&mut self) {
        self.board = [' '; 9];
        self.turn = 'X';
        self.outcome = None;
    }
    pub fn handle_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('r') => self.reset(),
            KeyCode::Char(c @ '1'..='9') if !self.cpu_to_move() => self.play(c as usize - '1' as usize),
            _ => {}
        }
    }

    /// Whether the game is waiting on the CPU.
    pub fn cpu_to_move(&self) -> bool {
        self.outcome.is_none() && self.cpu.is_some_and(|(mark, _)| mark == self.turn)
    }

    /// Play the CPU's move. Easy plays anywhere, Normal takes a win or blocks
    /// one and otherwise plays anywhere, Hard searches the whole game tree
    /// (minimax) and never loses.
    pub fn cpu_move(&mut self) {
        let Some((me, level)) = self.cpu.filter(|_| self.cpu_to_move()) else {
            return;
        };
        let them = other(me);
        let empty: Vec<usize> = (0..9).filter(|&i| self.board[i] == ' ').collect();
        let choice = match level {
            Level::Easy => None,
            Level::Normal => completing(&self.board, me).or_else(|| completing(&self.board, them)),
            Level::Hard => {
                let mut board = self.board;
                let scored: Vec<(usize, i32)> = empty
                    .iter()
                    .map(|&i| {
                        board[i] = me;
                        let score = minimax(&mut board, them, me, 1);
                        board[i] = ' ';
                        (i, score)
                    })
                    .collect();
                let best = scored.iter().map(|&(_, s)| s).max();
                let best: Vec<usize> = scored.iter().filter(|&&(_, s)| Some(s) == best).map(|&(i, _)| i).collect();
                // Equally good moves are picked at random so games vary.
                Some(best[self.random() % best.len()])
            }
        };
        let i = choice.unwrap_or_else(|| empty[self.random() % empty.len()]);
        self.play(i);
    }

    fn random(&mut self) -> usize {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed as usize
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

fn other(mark: char) -> char {
    if mark == 'X' { 'O' } else { 'X' }
}

/// An empty square that would complete a line for `mark`.
fn completing(board: &[char; 9], mark: char) -> Option<usize> {
    (0..9).find(|&i| {
        let mut b = *board;
        b[i] == ' ' && {
            b[i] = mark;
            winning_line(&b).is_some()
        }
    })
}

/// The value of `board` for `me` with `turn` to play: positive if `me` wins
/// with best play (sooner is higher), negative if `me` loses, 0 for a draw.
fn minimax(board: &mut [char; 9], turn: char, me: char, depth: i32) -> i32 {
    if let Some([a, _, _]) = winning_line(board) {
        return if board[a] == me { 10 - depth } else { depth - 10 };
    }
    let mut best: Option<i32> = None;
    for i in 0..9 {
        if board[i] != ' ' {
            continue;
        }
        board[i] = turn;
        let score = minimax(board, other(turn), me, depth + 1);
        board[i] = ' ';
        best = Some(match best {
            None => score,
            Some(b) if turn == me => b.max(score),
            Some(b) => b.min(score),
        });
    }
    best.unwrap_or(0)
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

    /// Explore every possible opponent reply; the CPU must never lose.
    fn never_loses(game: &TicTacToe, cpu: char) -> bool {
        if let Some(result) = game.outcome {
            return result != other(cpu);
        }
        if game.cpu_to_move() {
            let mut g = game.clone();
            g.cpu_move();
            return never_loses(&g, cpu);
        }
        (0..9).filter(|&i| game.board[i] == ' ').all(|i| {
            let mut g = game.clone();
            g.play(i);
            never_loses(&g, cpu)
        })
    }

    #[test]
    fn hard_cpu_never_loses() {
        for seed in [1, 7, 12_345] {
            for mark in ['X', 'O'] {
                let game = TicTacToe { cpu: Some((mark, Level::Hard)), seed, ..TicTacToe::default() };
                assert!(never_loses(&game, mark), "lost as {mark} with seed {seed}");
            }
        }
    }

    #[test]
    fn normal_cpu_wins_then_blocks() {
        let mut game = TicTacToe { cpu: Some(('O', Level::Normal)), ..TicTacToe::default() };
        game.board = ['O', 'O', ' ', 'X', 'X', ' ', 'X', ' ', ' '];
        game.turn = 'O';
        game.cpu_move();
        assert_eq!(game.outcome, Some('O'), "should take the win at 3");
        let mut game = TicTacToe { cpu: Some(('O', Level::Normal)), ..TicTacToe::default() };
        game.board = ['X', 'X', ' ', ' ', 'O', ' ', ' ', ' ', ' '];
        game.turn = 'O';
        game.cpu_move();
        assert_eq!(game.board[2], 'O', "should block at 3");
    }

    #[test]
    fn keys_wait_for_the_cpu() {
        let mut game = TicTacToe { cpu: Some(('X', Level::Easy)), ..TicTacToe::default() };
        game.handle_key(KeyCode::Char('5'));
        assert_eq!(game.board, [' '; 9], "X belongs to the CPU");
        game.cpu_move();
        assert_eq!(game.board.iter().filter(|c| **c == 'X').count(), 1);
        game.handle_key(KeyCode::Char('r'));
        assert!(game.cpu.is_some(), "restart keeps the opponent");
    }

    #[test]
    fn detects_draw() {
        let board = ['X', 'O', 'X', 'X', 'O', 'O', 'O', 'X', 'X'];
        assert_eq!(outcome(&board), Some('D'));
    }
}
