use std::collections::VecDeque;

use crossterm::event::KeyCode;

pub const WIDTH: i16 = 30;
pub const HEIGHT: i16 = 16;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Direction { Up, Down, Left, Right }

pub struct Snake {
    pub body: VecDeque<(i16, i16)>,
    pub food: (i16, i16),
    pub direction: Direction,
    pub score: u32,
    pub over: bool,
    pub paused: bool,
    next_food: usize,
}

impl Default for Snake {
    fn default() -> Self {
        Self { body: VecDeque::from([(15, 8), (14, 8), (13, 8)]), food: (20, 8), direction: Direction::Right, score: 0, over: false, paused: false, next_food: 0 }
    }
}

impl Snake {
    pub fn reset(&mut self) { *self = Self::default(); }
    pub fn handle_key(&mut self, key: KeyCode) {
        let next = match key { KeyCode::Up | KeyCode::Char('w') => Some(Direction::Up), KeyCode::Down | KeyCode::Char('s') => Some(Direction::Down), KeyCode::Left | KeyCode::Char('a') => Some(Direction::Left), KeyCode::Right | KeyCode::Char('d') => Some(Direction::Right), KeyCode::Char(' ') => { self.paused = !self.paused; None }, KeyCode::Char('r') => { self.reset(); None }, _ => None };
        if let Some(d) = next { if !matches!((self.direction, d), (Direction::Up, Direction::Down)|(Direction::Down, Direction::Up)|(Direction::Left, Direction::Right)|(Direction::Right, Direction::Left)) { self.direction = d; } }
    }
    pub fn step(&mut self) {
        if self.over || self.paused { return; }
        let (x,y) = *self.body.front().unwrap();
        let head = match self.direction { Direction::Up => (x,y-1), Direction::Down => (x,y+1), Direction::Left => (x-1,y), Direction::Right => (x+1,y) };
        let eating = head == self.food;
        if head.0 < 0 || head.0 >= WIDTH || head.1 < 0 || head.1 >= HEIGHT || self.body.iter().take(self.body.len() - usize::from(!eating)).any(|p| *p == head) { self.over = true; return; }
        self.body.push_front(head);
        if eating { self.score += 10; self.next_food += 1; self.food = ((self.next_food * 7 + 3) as i16 % WIDTH, (self.next_food * 5 + 2) as i16 % HEIGHT); } else { self.body.pop_back(); }
    }
}
