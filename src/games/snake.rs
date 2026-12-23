use std::collections::VecDeque;

use crossterm::event::KeyCode;

/// The classic board size.
const WIDTH: i16 = 30;
const HEIGHT: i16 = 16;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Direction { Up, Down, Left, Right }

pub struct Snake {
    pub width: i16,
    pub height: i16,
    pub body: VecDeque<(i16, i16)>,
    pub food: (i16, i16),
    pub direction: Direction,
    pub score: u32,
    pub over: bool,
    pub paused: bool,
    next_food: usize,
}

impl Default for Snake {
    fn default() -> Self { Self::new(WIDTH, HEIGHT) }
}

impl Snake {
    /// A new game on a `width`×`height` board, starting in the middle heading right.
    pub fn new(width: i16, height: i16) -> Self {
        let (cx, cy) = (width / 2, height / 2);
        Self { width, height, body: VecDeque::from([(cx, cy), (cx - 1, cy), (cx - 2, cy)]), food: ((cx + 5).min(width - 1), cy), direction: Direction::Right, score: 0, over: false, paused: false, next_food: 0 }
    }
    pub fn reset(&mut self) { *self = Self::new(self.width, self.height); }
    pub fn handle_key(&mut self, key: KeyCode) {
        let next = match key { KeyCode::Up | KeyCode::Char('w') => Some(Direction::Up), KeyCode::Down | KeyCode::Char('s') => Some(Direction::Down), KeyCode::Left | KeyCode::Char('a') => Some(Direction::Left), KeyCode::Right | KeyCode::Char('d') => Some(Direction::Right), KeyCode::Char(' ') => { self.paused = !self.paused; None }, KeyCode::Char('r') => { self.reset(); None }, _ => None };
        if let Some(d) = next { if !matches!((self.direction, d), (Direction::Up, Direction::Down)|(Direction::Down, Direction::Up)|(Direction::Left, Direction::Right)|(Direction::Right, Direction::Left)) { self.direction = d; } }
    }
    pub fn step(&mut self) {
        if self.over || self.paused { return; }
        let (x,y) = *self.body.front().unwrap();
        let head = match self.direction { Direction::Up => (x,y-1), Direction::Down => (x,y+1), Direction::Left => (x-1,y), Direction::Right => (x+1,y) };
        let eating = head == self.food;
        if head.0 < 0 || head.0 >= self.width || head.1 < 0 || head.1 >= self.height || self.body.iter().take(self.body.len() - usize::from(!eating)).any(|p| *p == head) { self.over = true; return; }
        self.body.push_front(head);
        if eating { self.score += 10; self.next_food += 1; self.food = ((self.next_food * 7 + 3) as i16 % self.width, (self.next_food * 5 + 2) as i16 % self.height); } else { self.body.pop_back(); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_boards_start_centred_and_keep_their_size() {
        let mut game = Snake::new(16, 10);
        assert_eq!(game.body.front(), Some(&(8, 5)));
        assert_eq!(game.food, (13, 5));
        game.reset();
        assert_eq!((game.width, game.height), (16, 10));
    }

    #[test]
    fn walls_follow_the_board_size() {
        let mut game = Snake::new(16, 10);
        for _ in 0..7 { game.step(); }
        assert!(!game.over);
        game.step();
        assert!(game.over, "head should hit the right wall at x = 16");
    }
}
