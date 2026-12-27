//! Chicken Hope: cross five lanes, then face a faster set of traffic.

use std::time::{SystemTime, UNIX_EPOCH};

use crossterm::event::KeyCode;

pub const WIDTH: i32 = 17;
pub const HEIGHT: i32 = 11;
const START: (i32, i32) = (WIDTH / 2, HEIGHT - 1);
const HOP_TIME: f32 = 0.14;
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

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Ready,
    Crossing,
    Hit,
    Cleared,
    Over,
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
    pub phase: Phase,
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
            lives: 3,
            phase: Phase::Ready,
            paused: false,
            notice: 0.0,
            seed: seed.max(1),
        };
        game.deal_traffic();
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

    fn deal_traffic(&mut self) {
        self.lanes.clear();
        for (i, row) in (1..HEIGHT).rev().step_by(2).enumerate() {
            let direction = if i % 2 == 0 { 1.0 } else { -1.0 };
            let speed = 2.1 + i as f32 * 0.35 + self.random() * 0.4;
            let speed = speed * (1.0 + self.score.min(18) as f32 * 0.045);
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
            KeyCode::Char('p' | 'P') if self.phase == Phase::Crossing => {
                self.paused = !self.paused;
                return;
            }
            _ => {}
        }
        if self.paused || !matches!(self.phase, Phase::Ready | Phase::Crossing) {
            return;
        }
        let direction = match key {
            KeyCode::Up | KeyCode::Char('w' | 'k' | ' ') => (0, -1),
            KeyCode::Down | KeyCode::Char('s' | 'j') => (0, 1),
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
        let to = ((x + dx).clamp(0, WIDTH - 1), (y + dy).clamp(0, HEIGHT - 1));
        if to != self.position {
            if dx != 0 {
                self.facing_left = dx < 0;
            }
            self.phase = Phase::Crossing;
            self.hop = Some(Hop { to, elapsed: 0.0 });
        }
    }

    /// Position in tiles and the height of the hop as a fraction of its peak.
    pub fn pose(&self) -> (f32, f32, f32) {
        let (x, y) = (self.position.0 as f32, self.position.1 as f32);
        let Some(hop) = self.hop else {
            return (x, y, 0.0);
        };
        let t = (hop.elapsed / HOP_TIME).min(1.0);
        (
            x + (hop.to.0 as f32 - x) * t,
            y + (hop.to.1 as f32 - y) * t,
            4.0 * t * (1.0 - t),
        )
    }

    pub fn update(&mut self, mut dt: f32) {
        if self.paused {
            return;
        }
        while dt > 0.0 {
            // Sample movement often enough to catch traffic throughout a hop.
            let step = dt.min(1.0 / 120.0);
            match self.phase {
                Phase::Crossing => self.step(step),
                Phase::Hit | Phase::Cleared => {
                    self.notice -= step;
                    if self.notice <= 0.0 {
                        if self.phase == Phase::Cleared {
                            self.deal_traffic();
                        }
                        self.position = START;
                        self.facing_left = false;
                        self.phase = Phase::Ready;
                    }
                }
                Phase::Ready | Phase::Over => break,
            }
            dt -= step;
        }
    }

    fn step(&mut self, dt: f32) {
        for lane in &mut self.lanes {
            for car in &mut lane.cars {
                car.x = wrap(car.x + lane.direction * lane.speed * dt);
            }
        }
        if let Some(hop) = &mut self.hop {
            hop.elapsed += dt;
        }
        let (x, y, _) = self.pose();
        let row = y.round() as i32;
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
            self.phase = if self.lives == 0 {
                Phase::Over
            } else {
                Phase::Hit
            };
            self.notice = 0.65;
            return;
        }
        if let Some(hop) = self.hop.filter(|hop| hop.elapsed >= HOP_TIME) {
            self.position = hop.to;
            self.hop = None;
            if self.position.1 == 0 {
                self.score += 1;
                self.best = self.best.max(self.score);
                self.phase = Phase::Cleared;
                self.notice = 0.65;
                self.queued = None;
            } else if let Some(direction) = self.queued.take() {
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
            [9, 7, 5, 3, 1]
        );
        assert!(game.lanes.iter().all(|l| l.cars.len() == 3));
        assert_eq!(game.lanes[0].direction, -game.lanes[1].direction);
    }

    #[test]
    fn reaches_the_top_scores_and_returns_to_start() {
        let mut game = ChickenHope::seeded(1);
        game.lanes.clear();
        game.position = (START.0, 1);
        game.handle_key(KeyCode::Up);
        game.update(0.2);
        assert_eq!((game.score, game.best, game.position), (1, 1, (START.0, 0)));
        game.update(0.65);
        assert_eq!(game.position, START);
        assert_eq!(game.lanes.len(), 5);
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
        assert_eq!(game.lanes[0].cars[0].x, before);
        game.handle_key(KeyCode::Right);
        game.update(0.2);
        assert_ne!(game.lanes[0].cars[0].x, before);
        let before = game.lanes[0].cars[0].x;
        game.handle_key(KeyCode::Char('p'));
        game.update(0.2);
        assert_eq!(game.lanes[0].cars[0].x, before);
    }
}
