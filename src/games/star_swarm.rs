//! Star Swarm: a fixed shooter. A formation of drones marches side to side,
//! stepping down at each edge and dropping bombs, while the ship below
//! shoots up at them from behind crumbling asteroids. Now and then a comet
//! streaks across the top for bonus points. Distances are in pixels at the
//! smallest scale, x to the right and y down.

use std::time::{SystemTime, UNIX_EPOCH};

use crossterm::event::KeyCode;

pub const WIDTH: i32 = 76;
pub const HEIGHT: i32 = 44;
pub const ROWS: usize = 4;
pub const COLS: usize = 8;
pub const DRONE_W: i32 = 5;
pub const DRONE_H: i32 = 4;
const PITCH_X: i32 = 8;
const PITCH_Y: i32 = 5;
pub const SHIP_W: i32 = 7;
pub const SHIP_H: i32 = 4;
/// The ship's top row; the ground is the bottom row.
pub const SHIP_Y: i32 = HEIGHT - 1 - SHIP_H;
/// The asteroids' top row, and each one's size.
pub const ROCK_Y: i32 = 33;
const ROCK_W: i32 = 10;
const ROCK_H: i32 = 4;
/// The comet's row, and its size.
pub const COMET_Y: i32 = 1;
pub const COMET_W: i32 = 6;
pub const LIVES: u8 = 3;
/// Points for a drone in each row.
const POINTS: [u32; ROWS] = [30, 20, 10, 10];
const COMET_POINTS: [u32; 4] = [50, 100, 150, 300];
/// Seconds between formation steps with every drone left, and with one.
const SLOWEST: f32 = 0.43;
const FASTEST: f32 = 0.03;
const SHOT_SPEED: f32 = 80.0;
const SHOT_LEN: f32 = 3.0;
const BOMB_SPEED: f32 = 26.0;
const SHIP_SPEED: f32 = 50.0;
const SHIP_STEP: f32 = 3.0;
/// How far a held key can set the ship's target ahead of it.
const LEAD: f32 = 2.0 * SHIP_STEP;
const COMET_SPEED: f32 = 24.0;
/// Seconds of a wave's title before it starts, of a lost ship's
/// explosion, and that a pop shows.
pub const WARMUP: f32 = 1.8;
pub const DYING: f32 = 1.5;
pub const POP: f32 = 0.5;
pub const POINTS_POP: f32 = 1.0;
const TICK: f32 = 1.0 / 120.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Comet {
    /// Its left edge.
    pub x: f32,
    /// 1 when flying right, -1 when flying left.
    pub dir: f32,
    pub points: u32,
}

/// Sparks where something was hit, with the points it scored, if shown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pop {
    pub x: f32,
    pub y: f32,
    pub age: f32,
    pub points: Option<u32>,
}

pub struct StarSwarm {
    /// Which drones are left, by row and column.
    pub alive: [[bool; COLS]; ROWS],
    /// The formation's top-left corner.
    pub ox: i32,
    pub oy: i32,
    dir: i32,
    /// Seconds until the next formation step.
    march: f32,
    /// Which of two poses the drones are in; it changes each step.
    pub frame: bool,
    /// The ship's centre, and where it is gliding to.
    pub ship: f32,
    target: f32,
    /// The ship's shot, its x and its top; one at a time.
    pub shot: Option<(f32, f32)>,
    /// Falling bombs, by x and bottom.
    pub bombs: Vec<(f32, f32)>,
    /// Asteroid pixels left, row by row.
    pub rock: Vec<bool>,
    pub comet: Option<Comet>,
    comet_in: f32,
    bomb_in: f32,
    pub pops: Vec<Pop>,
    pub score: u32,
    /// The best score since the app started.
    pub best: u32,
    pub lives: u8,
    pub wave: u32,
    /// Seconds before the wave starts.
    pub warmup: f32,
    /// Seconds since the ship was hit, while it explodes.
    pub hit: Option<f32>,
    pub over: bool,
    pub paused: bool,
    clock: f32,
    seed: u64,
}

impl Default for StarSwarm {
    fn default() -> Self {
        Self::new()
    }
}

impl StarSwarm {
    pub fn new() -> Self {
        Self::seeded(SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64))
    }

    pub fn seeded(seed: u64) -> Self {
        let mut g = Self {
            alive: [[true; COLS]; ROWS],
            ox: 0,
            oy: 0,
            dir: 1,
            march: 0.0,
            frame: false,
            ship: WIDTH as f32 / 2.0,
            target: WIDTH as f32 / 2.0,
            shot: None,
            bombs: Vec::new(),
            rock: Vec::new(),
            comet: None,
            comet_in: 0.0,
            bomb_in: 0.0,
            pops: Vec::new(),
            score: 0,
            best: 0,
            lives: LIVES,
            wave: 0,
            warmup: 0.0,
            hit: None,
            over: false,
            paused: false,
            clock: 0.0,
            seed: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
        };
        g.next_wave();
        g.comet_in = g.comet_wait();
        g
    }

    /// A new game, keeping the best score.
    pub fn reset(&mut self) {
        let best = self.best;
        *self = Self::new();
        self.best = best;
    }

    /// A full formation, starting a little lower each wave, and the
    /// asteroids made whole.
    fn next_wave(&mut self) {
        self.wave += 1;
        self.alive = [[true; COLS]; ROWS];
        self.ox = (WIDTH - formation_w()) / 2;
        self.oy = 5 + (self.wave as i32 - 1).min(4);
        self.dir = 1;
        self.march = self.interval();
        self.shot = None;
        self.bombs.clear();
        self.warmup = WARMUP;
        self.bomb_in = 1.0;
        self.rock = vec![false; (WIDTH * HEIGHT) as usize];
        for i in 0..4 {
            let left = WIDTH * (2 * i + 1) / 8 - ROCK_W / 2;
            for y in 0..ROCK_H {
                // Rounded ends: the top and bottom rows are shorter.
                let trim = if y == 0 { 2 } else { i32::from(y == ROCK_H - 1) };
                for x in trim..ROCK_W - trim {
                    self.rock[((ROCK_Y + y) * WIDTH + left + x) as usize] = true;
                }
            }
        }
    }

    pub fn rock_at(&self, x: i32, y: i32) -> bool {
        (0..WIDTH).contains(&x) && (0..HEIGHT).contains(&y) && self.rock[(y * WIDTH + x) as usize]
    }

    /// A drone's top-left corner.
    pub fn drone_at(&self, row: usize, col: usize) -> (i32, i32) {
        (self.ox + col as i32 * PITCH_X, self.oy + row as i32 * PITCH_Y)
    }

    /// The kind of drone in a row, 0 to 2, worth the most first.
    pub fn kind(row: usize) -> usize {
        row.min(2)
    }

    pub fn left(&self) -> usize {
        self.alive.iter().flatten().filter(|&&a| a).count()
    }

    pub fn handle_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('r') => self.reset(),
            _ if self.over => {}
            KeyCode::Char('p') => self.paused = !self.paused,
            _ if self.paused => {}
            KeyCode::Left | KeyCode::Char('a' | 'h') => self.aim(-SHIP_STEP),
            KeyCode::Right | KeyCode::Char('d' | 'l') => self.aim(SHIP_STEP),
            KeyCode::Up | KeyCode::Char(' ' | 'w' | 'k') => self.fire(),
            _ => {}
        }
    }

    /// Move the ship's target, keeping it close to the ship and on the
    /// field. Key presses only move the target, so the ship glides.
    fn aim(&mut self, dx: f32) {
        let edge = SHIP_W as f32 / 2.0 + 1.0;
        self.target = (self.target + dx).clamp(self.ship - LEAD, self.ship + LEAD).clamp(edge, WIDTH as f32 - edge);
    }

    fn fire(&mut self) {
        if self.shot.is_none() && self.hit.is_none() && self.warmup <= 0.0 {
            self.shot = Some((self.ship.floor(), SHIP_Y as f32 - SHOT_LEN));
        }
    }

    pub fn update(&mut self, dt: f32) {
        if self.over || self.paused {
            return;
        }
        self.clock += dt;
        while self.clock >= TICK && !self.over {
            self.clock -= TICK;
            self.step(TICK);
        }
    }

    fn step(&mut self, dt: f32) {
        for p in &mut self.pops {
            p.age += dt;
        }
        self.pops.retain(|p| p.age < if p.points.is_some() { POINTS_POP } else { POP });
        if let Some(t) = &mut self.hit {
            *t += dt;
            if *t >= DYING {
                self.hit = None;
                if self.lives == 0 {
                    self.over = true;
                    self.best = self.best.max(self.score);
                } else {
                    self.ship = WIDTH as f32 / 2.0;
                    self.target = self.ship;
                }
            }
            return;
        }
        let d = self.target - self.ship;
        self.ship += d.clamp(-SHIP_SPEED * dt, SHIP_SPEED * dt);
        if self.warmup > 0.0 {
            self.warmup -= dt;
            return;
        }
        self.march -= dt;
        if self.march <= 0.0 {
            self.march += self.interval();
            self.advance();
        }
        self.move_shot(dt);
        self.move_bombs(dt);
        self.move_comet(dt);
        self.bomb_in -= dt;
        if self.bomb_in <= 0.0 {
            self.drop_bomb();
        }
        if self.left() == 0 && self.hit.is_none() {
            self.next_wave();
        }
    }

    /// Seconds between steps: the fewer drones, the faster, and faster
    /// each wave.
    fn interval(&self) -> f32 {
        let share = self.left() as f32 / (ROWS * COLS) as f32;
        let wave = 0.92_f32.powi(self.wave as i32 - 1).max(0.6);
        (FASTEST + (SLOWEST - FASTEST) * share) * wave
    }

    /// Step the formation one pixel along, or down one at an edge and turn.
    /// Drones crush any asteroid under them, and reaching the ship's row
    /// ends the game.
    fn advance(&mut self) {
        self.frame = !self.frame;
        let cols: Vec<usize> = (0..COLS).filter(|&c| (0..ROWS).any(|r| self.alive[r][c])).collect();
        let (Some(&first), Some(&last)) = (cols.first(), cols.last()) else {
            return;
        };
        let left = self.drone_at(0, first).0 + self.dir;
        let right = self.drone_at(0, last).0 + DRONE_W + self.dir;
        if left < 1 || right > WIDTH - 1 {
            self.oy += 1;
            self.dir = -self.dir;
        } else {
            self.ox += self.dir;
        }
        let drones: Vec<(usize, usize)> = self.drones().collect();
        for (r, c) in drones {
            let (x, y) = self.drone_at(r, c);
            for yy in y..y + DRONE_H {
                for xx in x..x + DRONE_W {
                    if self.rock_at(xx, yy) {
                        self.rock[(yy * WIDTH + xx) as usize] = false;
                    }
                }
            }
            if y + DRONE_H > SHIP_Y {
                self.lives = 0;
                self.ship_hit();
            }
        }
    }

    /// The drones left, by row and column.
    pub fn drones(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        (0..ROWS).flat_map(move |r| (0..COLS).filter(move |&c| self.alive[r][c]).map(move |c| (r, c)))
    }

    fn move_shot(&mut self, dt: f32) {
        let Some((x, y)) = self.shot else {
            return;
        };
        let y = y - SHOT_SPEED * dt;
        let (px, py) = (x as i32, y.floor() as i32);
        self.shot = Some((x, y));
        let downed = self.drones().find(|&(r, c)| {
            let (dx, dy) = self.drone_at(r, c);
            (dx..dx + DRONE_W).contains(&px) && (dy..dy + DRONE_H).contains(&py)
        });
        if py < 0 {
            self.shot = None;
        } else if self.rock_at(px, py) {
            self.shot = None;
            self.blast(px, py);
        } else if let Some((r, c)) = downed {
            self.shot = None;
            self.alive[r][c] = false;
            self.score += POINTS[r];
            let (dx, dy) = self.drone_at(r, c);
            self.pops.push(Pop { x: (dx + DRONE_W / 2) as f32, y: (dy + DRONE_H / 2) as f32, age: 0.0, points: None });
        } else if let Some(comet) = self.comet
            && (comet.x..comet.x + COMET_W as f32).contains(&x)
            && (COMET_Y..COMET_Y + 2).contains(&py)
        {
            self.shot = None;
            self.comet = None;
            self.score += comet.points;
            let pop = Pop { x: comet.x + COMET_W as f32 / 2.0, y: COMET_Y as f32, age: 0.0, points: Some(comet.points) };
            self.pops.push(pop);
        }
    }

    fn move_bombs(&mut self, dt: f32) {
        let speed = (BOMB_SPEED + 2.0 * (self.wave - 1) as f32).min(40.0);
        let edge = SHIP_W as f32 / 2.0;
        let mut i = 0;
        while i < self.bombs.len() {
            let (x, y) = self.bombs[i];
            let y = y + speed * dt;
            self.bombs[i].1 = y;
            let (px, py) = (x as i32, y.floor() as i32);
            if py >= HEIGHT - 1 {
                self.bombs.swap_remove(i);
            } else if self.rock_at(px, py) {
                self.bombs.swap_remove(i);
                self.blast(px, py);
            } else if (SHIP_Y..SHIP_Y + SHIP_H).contains(&py) && (x - self.ship).abs() < edge {
                self.lives -= 1;
                self.ship_hit();
                return;
            } else {
                i += 1;
            }
        }
    }

    fn ship_hit(&mut self) {
        self.hit = Some(0.0);
        self.bombs.clear();
        self.shot = None;
        self.pops.push(Pop { x: self.ship, y: (SHIP_Y + SHIP_H / 2) as f32, age: 0.0, points: None });
    }

    /// Knock out the asteroid pixel at (`x`, `y`) and some around it.
    fn blast(&mut self, x: i32, y: i32) {
        for (dx, dy) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
            let (bx, by) = (x + dx, y + dy);
            if self.rock_at(bx, by) && ((dx, dy) == (0, 0) || self.random().is_multiple_of(2)) {
                self.rock[(by * WIDTH + bx) as usize] = false;
            }
        }
    }

    /// A bomb from the lowest drone of a column: half the time the column
    /// nearest the ship, otherwise any.
    fn drop_bomb(&mut self) {
        let wave = self.wave as f32 - 1.0;
        self.bomb_in = (0.5 + (self.random() % 100) as f32 / 100.0) * 0.93_f32.powf(wave).max(0.5);
        if self.bombs.len() >= (3 + self.wave as usize / 2).min(6) {
            return;
        }
        let cols: Vec<usize> = (0..COLS).filter(|&c| (0..ROWS).any(|r| self.alive[r][c])).collect();
        if cols.is_empty() {
            return;
        }
        let (aimed, any) = (self.random().is_multiple_of(2), self.random() as usize % cols.len());
        let near = |c: &&usize| (self.drone_at(0, **c).0 as f32 + DRONE_W as f32 / 2.0 - self.ship).abs();
        let col = if aimed { *cols.iter().min_by(|a, b| near(a).total_cmp(&near(b))).unwrap() } else { cols[any] };
        let row = (0..ROWS).rev().find(|&r| self.alive[r][col]).unwrap();
        let (x, y) = self.drone_at(row, col);
        self.bombs.push(((x + DRONE_W / 2) as f32, (y + DRONE_H) as f32));
    }

    fn move_comet(&mut self, dt: f32) {
        match &mut self.comet {
            Some(c) => {
                c.x += c.dir * COMET_SPEED * dt;
                if c.x < -(COMET_W as f32) - 1.0 || c.x > WIDTH as f32 + 1.0 {
                    self.comet = None;
                }
            }
            None => {
                self.comet_in -= dt;
                if self.comet_in <= 0.0 {
                    self.comet_in = self.comet_wait();
                    let right = self.random().is_multiple_of(2);
                    let points = COMET_POINTS[self.random() as usize % COMET_POINTS.len()];
                    let (x, dir) = if right { (-(COMET_W as f32), 1.0) } else { (WIDTH as f32, -1.0) };
                    self.comet = Some(Comet { x, dir, points });
                }
            }
        }
    }

    fn comet_wait(&mut self) -> f32 {
        14.0 + (self.random() % 10) as f32
    }

    fn random(&mut self) -> u64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed
    }
}

fn formation_w() -> i32 {
    (COLS as i32 - 1) * PITCH_X + DRONE_W
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A game under way: past the wave's title, with no bombs to come.
    fn playing() -> StarSwarm {
        let mut g = StarSwarm::seeded(1);
        g.warmup = 0.0;
        g.bomb_in = f32::INFINITY;
        g.comet_in = f32::INFINITY;
        g
    }

    fn run(g: &mut StarSwarm, secs: f32) {
        for _ in 0..(secs / TICK).round() as usize {
            g.update(TICK);
        }
    }

    #[test]
    fn the_formation_marches_and_steps_down_at_the_edges() {
        let mut g = playing();
        let (ox, oy) = (g.ox, g.oy);
        g.march = 0.0;
        g.update(TICK);
        assert_eq!((g.ox, g.oy), (ox + 1, oy));
        // March to the right edge, then down and back.
        while g.oy == oy {
            g.march = 0.0;
            g.update(TICK);
        }
        assert_eq!(g.drone_at(0, COLS - 1).0 + DRONE_W, WIDTH - 1);
        g.march = 0.0;
        g.update(TICK);
        assert_eq!((g.oy, g.drone_at(0, COLS - 1).0 + DRONE_W), (oy + 1, WIDTH - 2));
    }

    #[test]
    fn fewer_drones_march_faster() {
        let mut g = playing();
        let full = g.interval();
        g.alive = [[false; COLS]; ROWS];
        g.alive[0][0] = true;
        assert!(g.interval() < full / 5.0);
    }

    #[test]
    fn a_shot_downs_a_drone_and_scores_by_row() {
        let mut g = playing();
        // A column clear of the asteroids.
        let (x, _) = g.drone_at(ROWS - 1, 1);
        (g.ship, g.target) = ((x + 2) as f32, (x + 2) as f32);
        g.handle_key(KeyCode::Char(' '));
        let first = g.shot;
        g.handle_key(KeyCode::Char(' '));
        assert_eq!(g.shot, first, "one shot at a time");
        g.march = f32::INFINITY;
        run(&mut g, 0.6);
        assert!(!g.alive[ROWS - 1][1] && g.alive[ROWS - 2][1], "the lowest drone in the column");
        assert_eq!((g.score, g.shot, g.left()), (10, None, ROWS * COLS - 1));
        assert_eq!(g.pops.len(), 1);
        // The next shot up the same column hits the drone above.
        g.handle_key(KeyCode::Char(' '));
        run(&mut g, 0.6);
        assert!(!g.alive[ROWS - 2][1] && g.score == 20);
    }

    #[test]
    fn shots_and_bombs_chip_the_asteroids() {
        let mut g = playing();
        let x = WIDTH / 8;
        let before = g.rock.iter().filter(|&&r| r).count();
        g.ship = x as f32;
        g.handle_key(KeyCode::Up);
        run(&mut g, 0.2);
        assert_eq!(g.shot, None);
        let after_shot = g.rock.iter().filter(|&&r| r).count();
        assert!(after_shot < before && !g.rock_at(x, ROCK_Y + ROCK_H - 1));
        g.bombs.push((x as f32 + 1.0, ROCK_Y as f32 - 3.0));
        run(&mut g, 0.3);
        assert!(g.bombs.is_empty() && g.rock.iter().filter(|&&r| r).count() < after_shot);
    }

    #[test]
    fn a_bomb_costs_a_life_and_the_last_one_ends_the_game() {
        let mut g = playing();
        g.score = 120;
        for lives in (0..LIVES).rev() {
            g.bombs.push((g.ship, SHIP_Y as f32 - 1.0));
            run(&mut g, 0.2);
            assert_eq!((g.lives, g.hit.is_some(), g.bombs.len()), (lives, true, 0));
            let oy = g.oy;
            run(&mut g, DYING);
            assert_eq!(g.oy, oy, "the formation waits");
            assert_eq!(g.over, lives == 0);
        }
        assert_eq!(g.best, 120);
        g.handle_key(KeyCode::Char('r'));
        assert!(!g.over && g.lives == LIVES && g.score == 0 && g.best == 120);
    }

    #[test]
    fn reaching_the_ship_ends_the_game() {
        let mut g = playing();
        g.oy = SHIP_Y - (ROWS as i32 - 1) * PITCH_Y - DRONE_H;
        g.march = 0.0;
        while g.hit.is_none() {
            g.march = 0.0;
            g.update(TICK);
        }
        assert_eq!(g.lives, 0);
        run(&mut g, DYING + 0.1);
        assert!(g.over);
    }

    #[test]
    fn clearing_the_formation_brings_a_faster_lower_wave() {
        let mut g = playing();
        let (oy, interval) = (g.oy, g.interval());
        g.rock.iter_mut().for_each(|r| *r = false);
        g.alive = [[false; COLS]; ROWS];
        g.update(TICK);
        assert_eq!((g.wave, g.left(), g.oy), (2, ROWS * COLS, oy + 1));
        assert!(g.warmup > 0.0 && g.interval() < interval);
        assert!(g.rock.iter().any(|&r| r), "the asteroids are whole again");
    }

    #[test]
    fn the_ship_glides_while_a_key_is_held_and_stays_on_the_field() {
        let mut g = playing();
        let start = g.ship;
        for _ in 0..15 {
            g.handle_key(KeyCode::Left);
            run(&mut g, 1.0 / 30.0);
        }
        assert!((start - g.ship - SHIP_SPEED / 2.0).abs() < 3.0, "half a second at full speed");
        for _ in 0..120 {
            g.handle_key(KeyCode::Left);
            run(&mut g, 1.0 / 30.0);
        }
        assert_eq!(g.ship, SHIP_W as f32 / 2.0 + 1.0);
    }

    #[test]
    fn comets_fly_in_from_an_edge_and_can_be_shot() {
        let mut g = playing();
        g.comet_in = 0.0;
        g.update(TICK);
        let c = g.comet.expect("a comet");
        assert!(c.x == -(COMET_W as f32) || c.x == WIDTH as f32);
        // Fire as it comes, so the shot meets it over the ship.
        g.alive = [[false; COLS]; ROWS];
        g.alive[0][0] = true;
        (g.ox, g.march) = (0, f32::INFINITY);
        (g.ship, g.target) = (38.0, 38.0);
        g.comet = Some(Comet { x: 24.0, dir: 1.0, points: 150 });
        g.handle_key(KeyCode::Up);
        run(&mut g, 0.6);
        assert_eq!((g.comet, g.score), (None, 150));
        assert_eq!(g.pops.last().unwrap().points, Some(150));
        // One that gets by flies off the other side.
        g.comet = Some(Comet { x: WIDTH as f32 - 2.0, dir: 1.0, points: 50 });
        run(&mut g, 0.5);
        assert_eq!(g.comet, None);
    }

    #[test]
    fn nothing_moves_while_paused_or_before_the_wave_starts() {
        let mut g = StarSwarm::seeded(2);
        let (ox, oy) = (g.ox, g.oy);
        g.handle_key(KeyCode::Up);
        run(&mut g, 1.0);
        assert_eq!((g.ox, g.oy, g.shot), (ox, oy, None), "the wave's title shows first");
        run(&mut g, WARMUP);
        assert_ne!(g.ox, ox);
        g.handle_key(KeyCode::Char('p'));
        let ox = g.ox;
        g.handle_key(KeyCode::Up);
        run(&mut g, 2.0);
        assert_eq!((g.ox, g.shot), (ox, None));
    }
}
