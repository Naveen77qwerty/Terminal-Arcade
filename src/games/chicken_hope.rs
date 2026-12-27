//! Chicken Hope: hop through an endless road of moving traffic.

use std::time::{SystemTime, UNIX_EPOCH};

use crossterm::event::KeyCode;

pub const WIDTH: i32 = 17;
pub const HEIGHT: i32 = 11;
const START: (i32, i32) = (WIDTH / 2, 0);
const LIVES: u8 = 3;
const HOP_TIME: f32 = 0.14;
const VIEW_BEHIND: i32 = 3;
// Keep the seam off the board, even for trucks entering from the left.
const TRAFFIC_LEFT: f32 = -3.0;
const TRAFFIC_SPAN: f32 = WIDTH as f32 + 6.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Car {
    pub x: f32,
    pub width: f32,
    pub color: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lane {
    pub row: i32,
    pub direction: f32,
    speed: f32,
    pub cars: Vec<Car>,
}

#[derive(Clone, Copy)]
struct Hop {
    to: (i32, i32),
    elapsed: f32,
}

pub struct ChickenHope {
    position: (i32, i32),
    hop: Option<Hop>,
    queued: Option<(i32, i32)>,
    pub facing_left: bool,
    pub lanes: Vec<Lane>,
    pub score: u32,
    pub best: u32,
    pub lives: u8,
    frontier: i32,
    pub paused: bool,
    notice: f32,
    seed: u64,
}

impl Default for ChickenHope {
    fn default() -> Self {
        Self::new()
    }
}

impl ChickenHope {
    pub fn new() -> Self {
        Self::seeded(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(1, |d| d.as_nanos() as u64),
        )
    }

    fn seeded(seed: u64) -> Self {
        let mut game = Self {
            position: START,
            hop: None,
            queued: None,
            facing_left: false,
            lanes: Vec::new(),
            score: 0,
            best: 0,
            lives: LIVES,
            frontier: 0,
            paused: false,
            notice: 0.0,
            seed: seed.max(1),
        };
        game.extend_road();
        game
    }

    pub fn reset(&mut self) {
        let best = self.best;
        *self = Self::new();
        self.best = best;
    }

    fn random(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 48) as f32 / 65_536.0
    }

    fn extend_road(&mut self) {
        let bottom = self.frontier - VIEW_BEHIND;
        self.lanes.retain(|lane| lane.row >= bottom);
        let next = self.lanes.last().map_or(1, |lane| lane.row + 2);
        // Generate one extra row for the leading edge of the scrolling view.
        for row in (next..=self.top_row() + 1).step_by(2) {
            let direction = if row % 4 == 1 { 1.0 } else { -1.0 };
            let pace = (row / 2).min(28) as f32;
            let speed = 2.1 + pace * 0.14 + self.random() * 0.4;
            let offset = self.random() * TRAFFIC_SPAN;
            let cars = (0..3)
                .map(|j| Car {
                    // One vehicle per slot, with room to cross even between trucks.
                    x: wrap(offset + j as f32 * TRAFFIC_SPAN / 3.0 + self.random() * 2.0),
                    width: if self.random() < 0.36 { 2.5 } else { 1.5 },
                    color: (self.random() * 4.0) as usize,
                })
                .collect();
            self.lanes.push(Lane {
                row,
                direction,
                speed,
                cars,
            });
        }
    }

    pub fn handle_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('r' | 'R') => return self.reset(),
            KeyCode::Char('p' | 'P') => {
                self.paused = !self.paused;
                return;
            }
            _ => {}
        }
        if self.paused || self.recovering() {
            return;
        }
        let direction = match key {
            KeyCode::Up | KeyCode::Char('w' | 'k' | ' ') => (0, 1),
            KeyCode::Down | KeyCode::Char('s' | 'j') => (0, -1),
            KeyCode::Left | KeyCode::Char('a' | 'h') => (-1, 0),
            KeyCode::Right | KeyCode::Char('d' | 'l') => (1, 0),
            _ => return,
        };
        if self.hop.is_some() {
            self.queued = Some(direction);
        } else {
            self.start_hop(direction);
        }
    }

    fn start_hop(&mut self, (dx, dy): (i32, i32)) {
        let (x, y) = self.position;
        let oldest_safe_row = (self.checkpoint() - 2).max(0);
        let to = ((x + dx).clamp(0, WIDTH - 1), (y + dy).max(oldest_safe_row));
        if to != self.position {
            if dx != 0 {
                self.facing_left = dx < 0;
            }
            self.hop = Some(Hop { to, elapsed: 0.0 });
        }
    }

    fn checkpoint(&self) -> i32 {
        self.frontier - self.frontier % 2
    }

    fn hop_progress(&self) -> f32 {
        self.hop
            .map_or(0.0, |hop| (hop.elapsed / HOP_TIME).min(1.0))
    }

    pub fn top_row(&self) -> i32 {
        self.frontier + HEIGHT - 1 - VIEW_BEHIND
    }

    /// Canvas row in tiles, including the camera movement during a forward hop.
    pub fn screen_row(&self, row: i32) -> f32 {
        let scroll = if self.hop.is_some_and(|hop| hop.to.1 > self.frontier) {
            self.hop_progress()
        } else {
            0.0
        };
        (self.top_row() - row) as f32 + scroll
    }

    /// Screen position and the height of the hop as a fraction of its peak.
    pub fn pose(&self) -> (f32, f32, f32) {
        let (x, y) = self.position;
        let t = self.hop_progress();
        let (dx, dy) = self.hop.map_or((0, 0), |hop| (hop.to.0 - x, hop.to.1 - y));
        (
            x as f32 + dx as f32 * t,
            self.screen_row(y) - dy as f32 * t,
            4.0 * t * (1.0 - t),
        )
    }

    pub fn recovering(&self) -> bool {
        self.notice > 0.0
    }

    pub fn update(&mut self, mut dt: f32) {
        if self.paused {
            return;
        }
        while dt > 0.0 {
            // Sample movement often enough to catch traffic throughout a hop.
            let step = dt.min(1.0 / 120.0);
            self.step(step);
            dt -= step;
        }
    }

    fn step(&mut self, dt: f32) {
        for lane in &mut self.lanes {
            for car in &mut lane.cars {
                car.x = wrap(car.x + lane.direction * lane.speed * dt);
            }
        }
        if self.recovering() {
            self.notice -= dt;
            if self.notice <= 0.0 {
                if self.lives == 0 {
                    self.reset();
                } else {
                    self.position.1 = self.checkpoint();
                }
            }
            return;
        }
        if let Some(hop) = &mut self.hop {
            hop.elapsed += dt;
        }
        let (x, y) = self.position;
        let t = self.hop_progress();
        let (dx, dy) = self.hop.map_or((0, 0), |hop| (hop.to.0 - x, hop.to.1 - y));
        let x = x as f32 + dx as f32 * t;
        let row = y + (dy as f32 * t).round() as i32;
        let hit = self
            .lanes
            .iter()
            .filter(|lane| lane.row == row)
            .any(|lane| {
                lane.cars
                    .iter()
                    .any(|car| x + 0.8 > car.x && x + 0.2 < car.x + car.width)
            });
        if hit {
            self.position = (x.round() as i32, row);
            self.hop = None;
            self.queued = None;
            self.lives -= 1;
            self.notice = 0.5;
            return;
        }
        if let Some(hop) = self.hop.filter(|hop| hop.elapsed >= HOP_TIME) {
            self.position = hop.to;
            self.hop = None;
            if self.position.1 > self.frontier {
                self.frontier = self.position.1;
                self.score = (self.checkpoint() / 2) as u32;
                self.best = self.best.max(self.score);
                self.extend_road();
            }
            if let Some(direction) = self.queued.take() {
                self.start_hop(direction);
            }
        }
    }
}

fn wrap(x: f32) -> f32 {
    TRAFFIC_LEFT + (x - TRAFFIC_LEFT).rem_euclid(TRAFFIC_SPAN)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_has_alternating_traffic_lanes() {
        let game = ChickenHope::seeded(1);
        assert_eq!(
            game.lanes.iter().map(|l| l.row).collect::<Vec<_>>(),
            [1, 3, 5, 7]
        );
        assert!(game.lanes.iter().all(|l| l.cars.len() == 3));
        assert_eq!(game.lanes[0].direction, -game.lanes[1].direction);
    }

    #[test]
    fn crossing_adds_road_without_resetting_the_player() {
        let mut game = ChickenHope::seeded(1);
        // Remove the cars in the first lane to make the crossing deterministic.
        game.lanes[0].cars.clear();
        let top = game.top_row();
        for _ in 0..2 {
            game.handle_key(KeyCode::Up);
            game.update(0.2);
        }
        assert_eq!((game.score, game.best, game.position), (1, 1, (START.0, 2)));
        assert_eq!(game.top_row(), top + 2);
        assert!(game.lanes.iter().any(|lane| lane.row > top));
        assert!(game.lanes.len() <= HEIGHT as usize);
    }

    #[test]
    fn reset_keeps_the_best_score() {
        let mut game = ChickenHope::seeded(1);
        game.best = 4;
        game.reset();
        assert_eq!((game.score, game.best, game.lives), (0, 4, 3));
    }

    #[test]
    fn traffic_moves_but_pause_stops_it() {
        let mut game = ChickenHope::seeded(1);
        let before = game.lanes[0].cars[0].x;
        game.update(0.2);
        assert_ne!(game.lanes[0].cars[0].x, before);
        let before = game.lanes[0].cars[0].x;
        game.handle_key(KeyCode::Char('p'));
        game.update(0.2);
        assert_eq!(game.lanes[0].cars[0].x, before);
    }
}
