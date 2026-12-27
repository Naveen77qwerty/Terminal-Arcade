//! Chicken Hope: hop across moving traffic, reach the far bank, and try again.

use crossterm::event::KeyCode;

pub const WIDTH: i32 = 17;
pub const HEIGHT: i32 = 11;
const START_X: i32 = WIDTH / 2;
const START_Y: i32 = HEIGHT - 1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Car {
    /// The car's left edge, in tiles. Cars wrap at either side of the field.
    pub x: f32,
    pub width: f32,
    pub color: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lane {
    pub row: i32,
    pub direction: f32,
    pub speed: f32,
    pub cars: Vec<Car>,
}

pub struct ChickenHope {
    pub x: i32,
    pub y: i32,
    pub lanes: Vec<Lane>,
    pub score: u32,
    pub best: u32,
    pub lives: u8,
    pub over: bool,
    pub paused: bool,
    pub invulnerable: f32,
    clock: f32,
}

impl Default for ChickenHope {
    fn default() -> Self {
        Self::new()
    }
}

impl ChickenHope {
    pub fn new() -> Self {
        let lanes = (1..HEIGHT).step_by(2).enumerate().map(|(i, row)| {
            let direction = if i % 2 == 0 { 1.0 } else { -1.0 };
            let speed = 2.4 + i as f32 * 0.32;
            let cars = (0..3).map(|j| Car {
                x: j as f32 * WIDTH as f32 / 3.0 + (i * 3) as f32 % 4.0,
                width: if (i + j) % 3 == 0 { 2.0 } else { 1.0 },
                color: (i + j) % 4,
            }).collect();
            Lane { row: row as i32, direction, speed, cars }
        }).collect();
        Self {
            x: START_X,
            y: START_Y,
            lanes,
            score: 0,
            best: 0,
            lives: 3,
            over: false,
            paused: false,
            invulnerable: 0.0,
            clock: 0.0,
        }
    }

    pub fn reset(&mut self) {
        let best = self.best.max(self.score);
        *self = Self::new();
        self.best = best;
    }

    pub fn handle_key(&mut self, key: KeyCode) {
        if key == KeyCode::Char('r') {
            self.reset();
            return;
        }
        if key == KeyCode::Char('p') && !self.over {
            self.paused = !self.paused;
            return;
        }
        if self.over || self.paused { return; }
        let (dx, dy) = match key {
            KeyCode::Up | KeyCode::Char('w' | 'k') => (0, -1),
            KeyCode::Down | KeyCode::Char('s' | 'j') => (0, 1),
            KeyCode::Left | KeyCode::Char('a' | 'h') => (-1, 0),
            KeyCode::Right | KeyCode::Char('d' | 'l') => (1, 0),
            _ => return,
        };
        self.x = (self.x + dx).clamp(0, WIDTH - 1);
        self.y = (self.y + dy).clamp(0, HEIGHT - 1);
        if self.y == 0 {
            self.score += 1;
            self.best = self.best.max(self.score);
            self.x = START_X;
            self.y = START_Y;
            self.invulnerable = 0.55;
        }
        self.check_collision();
    }

    pub fn update(&mut self, dt: f32) {
        if self.over || self.paused || dt <= 0.0 { return; }
        self.clock += dt;
        let accel = 1.0 + self.score as f32 * 0.025;
        for lane in &mut self.lanes {
            let wrap = WIDTH as f32 + 3.0;
            for car in &mut lane.cars {
                car.x = (car.x + lane.direction * lane.speed * accel * dt).rem_euclid(wrap);
            }
        }
        self.invulnerable = (self.invulnerable - dt).max(0.0);
        self.check_collision();
    }

    fn check_collision(&mut self) {
        if self.invulnerable > 0.0 { return; }
        let hit = self.lanes.iter().filter(|lane| lane.row == self.y).any(|lane| {
            lane.cars.iter().any(|car| self.x as f32 + 0.8 > car.x && self.x as f32 + 0.2 < car.x + car.width)
        });
        if hit {
            self.lives = self.lives.saturating_sub(1);
            self.x = START_X;
            self.y = START_Y;
            self.invulnerable = 1.0;
            self.over = self.lives == 0;
            self.best = self.best.max(self.score);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_has_alternating_traffic_lanes() {
        let game = ChickenHope::new();
        assert_eq!(game.lanes.iter().map(|l| l.row).collect::<Vec<_>>(), [1, 3, 5, 7, 9]);
        assert!(game.lanes.iter().all(|l| l.cars.len() == 3));
        assert_eq!(game.lanes[0].direction, -game.lanes[1].direction);
    }

    #[test]
    fn reaches_the_top_scores_and_returns_to_start() {
        let mut game = ChickenHope::new();
        game.y = 1;
        game.invulnerable = 1.0;
        game.handle_key(KeyCode::Up);
        assert_eq!((game.score, game.best, game.x, game.y), (1, 1, START_X, START_Y));
    }

    #[test]
    fn reset_keeps_the_best_score() {
        let mut game = ChickenHope::new();
        game.score = 4;
        game.reset();
        assert_eq!((game.score, game.best, game.lives), (0, 4, 3));
    }

    #[test]
    fn traffic_moves_but_pause_stops_it() {
        let mut game = ChickenHope::new();
        let before = game.lanes[0].cars[0].x;
        game.update(0.2);
        assert_ne!(game.lanes[0].cars[0].x, before);
        let before = game.lanes[0].cars[0].x;
        game.paused = true;
        game.update(0.2);
        assert_eq!(game.lanes[0].cars[0].x, before);
    }
}
