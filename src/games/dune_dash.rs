//! Dune Dash: an endless runner. A rover races right across night dunes,
//! jumping crystal spikes and ducking under hover drones, faster and faster
//! until it crashes. Distances are in units, a pixel each at the smallest
//! scale, with the ground at height 0.

use std::time::{SystemTime, UNIX_EPOCH};

use crossterm::event::KeyCode;

/// The rover's left edge, from the left of the view.
pub const ROVER_X: f32 = 8.0;
pub const ROVER_W: f32 = 10.0;
/// The rover's height standing, and ducking.
pub const STAND: f32 = 7.0;
pub const DUCK: f32 = 4.2;
/// How high a jump goes, and how long it keeps the rover off the ground.
pub const PEAK: f32 = 16.0;
pub const AIRTIME: f32 = 0.62;
const JUMP: f32 = 4.0 * PEAK / AIRTIME;
const GRAVITY: f32 = 8.0 * PEAK / (AIRTIME * AIRTIME);
/// How fast ↓ pulls the rover down out of a jump.
const DROP: f32 = 160.0;
/// Seconds a press of ↓ keeps the rover ducking. Held down, the key repeats
/// sooner than this, so the rover stays down.
const DUCK_HOLD: f32 = 0.65;
/// Speed in units a second, at the start and at most, and how much it grows
/// each second.
pub const START_SPEED: f32 = 40.0;
pub const MAX_SPEED: f32 = 90.0;
const ACCEL: f32 = 0.7;
/// How far ahead new obstacles appear: beyond the edge of any view.
pub const SPAWN: f32 = 320.0;
/// Where the first obstacle waits at the start.
const FIRST: f32 = 110.0;
/// The distance run before drones join the crystals.
const DRONES_FROM: f32 = 400.0;
/// The least room between obstacles beyond a jump's length.
const ROOM: f32 = 14.0;
/// How much each hit box is trimmed on every side, so a graze is forgiven.
const INSET: f32 = 0.75;
/// Seconds after a crash before a jump starts a new run, so a key pressed
/// in the moment of the crash does not.
pub const GRACE: f32 = 0.6;
/// The physics step in seconds.
const TICK: f32 = 1.0 / 120.0;
/// Units run for each point.
const PER_POINT: f32 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A single small crystal.
    Shard,
    /// A tall crystal.
    Spire,
    /// A wide row of three crystals.
    Cluster,
    /// A drone low enough to jump over, too low to duck under.
    LowDrone,
    /// A drone to duck under, at the height of a standing rover's head.
    HighDrone,
}

impl Kind {
    /// Width and height.
    pub fn size(self) -> (f32, f32) {
        match self {
            Kind::Shard => (4.0, 6.0),
            Kind::Spire => (5.0, 9.0),
            Kind::Cluster => (12.0, 6.0),
            Kind::LowDrone | Kind::HighDrone => (10.0, 4.0),
        }
    }

    /// How high its underside is off the ground.
    pub fn lift(self) -> f32 {
        match self {
            Kind::LowDrone => 2.0,
            Kind::HighDrone => 5.0,
            _ => 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Obstacle {
    pub kind: Kind,
    /// Its left edge, from the left of the view.
    pub x: f32,
}

pub struct DuneDash {
    /// The rover's height off the ground, and how fast it is rising.
    pub y: f32,
    pub vy: f32,
    /// Obstacles ahead, nearest first.
    pub obstacles: Vec<Obstacle>,
    pub speed: f32,
    /// How far the rover has run.
    pub distance: f32,
    /// The best score since the app started.
    pub best: u32,
    /// Whether the run has begun: the rover waits for the first jump.
    pub started: bool,
    pub paused: bool,
    pub over: bool,
    /// Seconds since the crash.
    pub since_crash: f32,
    /// Seconds the rover keeps ducking.
    duck: f32,
    /// How far is still to run before the next obstacle appears.
    until_next: f32,
    /// Time not yet stepped, less than a tick.
    clock: f32,
    seed: u64,
}

impl Default for DuneDash {
    fn default() -> Self {
        Self::new()
    }
}

impl DuneDash {
    pub fn new() -> Self {
        Self::seeded(time_seed())
    }

    /// The run `seed` deals, waiting to start.
    pub fn seeded(seed: u64) -> Self {
        let mut g = Self {
            y: 0.0,
            vy: 0.0,
            obstacles: Vec::new(),
            speed: START_SPEED,
            distance: 0.0,
            best: 0,
            started: false,
            paused: false,
            over: false,
            since_crash: 0.0,
            duck: 0.0,
            until_next: 0.0,
            clock: 0.0,
            // Spread out seeds that differ in only a bit or two.
            seed: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
        };
        // Fill the way ahead up to where obstacles appear, so the first one
        // comes soon.
        let mut x = FIRST;
        while x < SPAWN {
            x += g.place(x);
        }
        g.until_next = x - SPAWN;
        g
    }

    /// A new run, waiting to start, keeping the best score.
    pub fn reset(&mut self) {
        let best = self.best;
        *self = Self::seeded(time_seed());
        self.best = best;
    }

    pub fn score(&self) -> u32 {
        (self.distance / PER_POINT) as u32
    }

    /// Whether the rover is down on the ground, ducking.
    pub fn ducking(&self) -> bool {
        self.duck > 0.0 && self.y == 0.0
    }

    pub fn handle_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Up | KeyCode::Char('w' | 'k' | ' ') => self.jump(),
            KeyCode::Down | KeyCode::Char('s' | 'j') => self.duck(),
            KeyCode::Char('p') if self.started && !self.over => self.paused = !self.paused,
            KeyCode::Char('r') => self.reset(),
            _ => {}
        }
    }

    /// Jump if on the ground. The first jump starts the run, and after a
    /// crash a jump starts a new one.
    fn jump(&mut self) {
        if self.over {
            if self.since_crash >= GRACE {
                self.reset();
                self.started = true;
            }
            return;
        }
        if self.paused {
            return;
        }
        self.started = true;
        if self.y == 0.0 {
            self.vy = JUMP;
            self.duck = 0.0;
        }
    }

    /// Duck for a moment, or in the air drop fast, ducking on landing.
    fn duck(&mut self) {
        if !self.started || self.paused || self.over {
            return;
        }
        if self.y > 0.0 {
            self.vy = self.vy.min(-DROP);
        }
        self.duck = DUCK_HOLD;
    }

    pub fn update(&mut self, dt: f32) {
        if self.over {
            self.since_crash += dt;
            return;
        }
        if !self.started || self.paused {
            return;
        }
        self.clock += dt;
        while self.clock >= TICK && !self.over {
            self.clock -= TICK;
            self.step(TICK);
        }
        if self.over {
            self.best = self.best.max(self.score());
        }
    }

    fn step(&mut self, dt: f32) {
        self.speed = (self.speed + ACCEL * dt).min(MAX_SPEED);
        let dx = self.speed * dt;
        self.distance += dx;
        for o in &mut self.obstacles {
            o.x -= dx;
        }
        self.obstacles.retain(|o| o.x + o.kind.size().0 > 0.0);
        self.until_next -= dx;
        if self.until_next <= 0.0 {
            self.until_next += self.place(SPAWN + self.until_next);
        }
        if self.y > 0.0 || self.vy > 0.0 {
            self.vy -= GRAVITY * dt;
            self.y = (self.y + self.vy * dt).max(0.0);
            if self.y == 0.0 {
                self.vy = 0.0;
            }
        }
        self.duck = (self.duck - dt).max(0.0);
        if self.obstacles.iter().any(|o| self.hits(o)) {
            self.over = true;
        }
    }

    /// Put a new obstacle at `x`, and return how far on the next one goes:
    /// past this one, a jump's length at the speed the rover will have by
    /// then, and some room to spare, so there is always time to land and
    /// jump again.
    fn place(&mut self, x: f32) -> f32 {
        let kind = self.pick();
        self.obstacles.push(Obstacle { kind, x });
        let arriving = (self.speed + ACCEL * (x - ROVER_X) / self.speed).min(MAX_SPEED);
        let stretch = 1.0 + (self.random() % 90) as f32 / 100.0;
        kind.size().0 + arriving * AIRTIME * stretch + ROOM
    }

    /// Crystals at first, then drones too.
    fn pick(&mut self) -> Kind {
        if self.distance >= DRONES_FROM {
            match self.random() % 100 {
                0..12 => return Kind::LowDrone,
                12..24 => return Kind::HighDrone,
                _ => {}
            }
        }
        match self.random() % 10 {
            0..4 => Kind::Shard,
            4..7 => Kind::Spire,
            _ => Kind::Cluster,
        }
    }

    fn hits(&self, o: &Obstacle) -> bool {
        let (w, h) = o.kind.size();
        let lift = o.kind.lift();
        let top = self.y + if self.ducking() { DUCK } else { STAND };
        ROVER_X + INSET < o.x + w - INSET
            && o.x + INSET < ROVER_X + ROVER_W - INSET
            && self.y + INSET < lift + h - INSET
            && lift + INSET < top - INSET
    }

    /// The key the library card's rover presses next: it ducks under a high
    /// drone as it nears, and jumps anything else when that puts the middle
    /// of the jump over it.
    pub fn autopilot(&self) -> Option<KeyCode> {
        let next = self.obstacles.iter().find(|o| o.x + o.kind.size().0 > ROVER_X)?;
        let (w, _) = next.kind.size();
        if next.kind == Kind::HighDrone {
            let ahead = next.x - (ROVER_X + ROVER_W);
            return (ahead < self.speed * 0.25).then_some(KeyCode::Down);
        }
        let centres = next.x + w / 2.0 - (ROVER_X + ROVER_W / 2.0);
        (self.y == 0.0 && centres <= self.speed * AIRTIME / 2.0).then_some(KeyCode::Up)
    }

    fn random(&mut self) -> u64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed
    }
}

fn time_seed() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A run under way at `speed`, with only `kind` ahead, its near edge
    /// `gap` units in front of the rover.
    fn lone(kind: Kind, speed: f32, gap: f32) -> DuneDash {
        let mut g = DuneDash::seeded(1);
        g.started = true;
        g.speed = speed;
        g.obstacles = vec![Obstacle { kind, x: ROVER_X + ROVER_W + gap }];
        g.until_next = f32::INFINITY;
        g
    }

    /// Run until the obstacle has passed or the rover crashes, pressing
    /// `key` before every tick; whether the rover got past.
    fn gets_past(g: &mut DuneDash, key: Option<KeyCode>) -> bool {
        while !g.over && !g.obstacles.is_empty() {
            if let Some(k) = key {
                g.handle_key(k);
            }
            g.update(TICK);
        }
        !g.over
    }

    #[test]
    fn the_rover_waits_for_the_first_jump() {
        let mut g = DuneDash::seeded(3);
        g.update(1.0);
        assert_eq!((g.distance, g.started), (0.0, false));
        g.handle_key(KeyCode::Down);
        g.handle_key(KeyCode::Char('p'));
        assert!(!g.ducking() && !g.paused, "nothing but a jump starts the run");
        g.handle_key(KeyCode::Char(' '));
        g.update(0.1);
        assert!(g.started && g.distance > 0.0 && g.y > 0.0);
    }

    #[test]
    fn a_jump_rises_to_its_peak_and_lands() {
        let mut g = lone(Kind::Shard, START_SPEED, 500.0);
        g.handle_key(KeyCode::Up);
        let (mut peak, mut time) = (0.0_f32, 0.0);
        while g.y > 0.0 || time == 0.0 {
            g.update(TICK);
            peak = peak.max(g.y);
            time += TICK;
        }
        assert!((peak - PEAK).abs() < 0.5, "peak {peak}");
        assert!((time - AIRTIME).abs() < 0.03, "airtime {time}");
        g.handle_key(KeyCode::Up);
        g.update(TICK);
        assert!(g.y > 0.0, "it can jump again once landed");
    }

    #[test]
    fn a_jump_in_the_air_does_nothing_and_down_drops_fast() {
        let mut g = lone(Kind::Shard, START_SPEED, 500.0);
        g.handle_key(KeyCode::Up);
        g.update(0.1);
        let vy = g.vy;
        g.handle_key(KeyCode::Up);
        assert_eq!(g.vy, vy);
        g.handle_key(KeyCode::Down);
        let mut time = 0.0;
        while g.y > 0.0 {
            g.update(TICK);
            time += TICK;
        }
        assert!(time < AIRTIME - 0.2, "landed after {time}s more");
        assert!(g.ducking(), "and lands ducking");
    }

    #[test]
    fn every_crystal_and_low_drone_can_be_jumped_at_any_speed() {
        for kind in [Kind::Shard, Kind::Spire, Kind::Cluster, Kind::LowDrone] {
            for speed in [START_SPEED, 60.0, MAX_SPEED] {
                assert!(!gets_past(&mut lone(kind, speed, 1.0), None), "{kind:?} hits a rover that stays put");
                let cleared = (0..200).map(|i| i as f32 * 0.5).any(|gap| {
                    let mut g = lone(kind, speed, gap);
                    g.handle_key(KeyCode::Up);
                    gets_past(&mut g, None)
                });
                assert!(cleared, "no jump clears {kind:?} at {speed}");
            }
        }
    }

    #[test]
    fn high_drones_are_ducked_and_low_drones_are_not() {
        for speed in [START_SPEED, MAX_SPEED] {
            assert!(gets_past(&mut lone(Kind::HighDrone, speed, 1.0), Some(KeyCode::Down)));
            assert!(!gets_past(&mut lone(Kind::HighDrone, speed, 1.0), None));
            assert!(!gets_past(&mut lone(Kind::LowDrone, speed, 1.0), Some(KeyCode::Down)));
        }
    }

    #[test]
    fn a_tap_of_down_ducks_for_a_moment() {
        let mut g = lone(Kind::Shard, START_SPEED, 500.0);
        g.handle_key(KeyCode::Down);
        assert!(g.ducking());
        g.update(DUCK_HOLD + 0.05);
        assert!(!g.ducking());
        g.handle_key(KeyCode::Down);
        g.handle_key(KeyCode::Up);
        g.update(TICK);
        assert!(!g.ducking() && g.y > 0.0, "jumping stands it up");
    }

    #[test]
    fn crashing_ends_the_run_and_keeps_the_best_score() {
        let mut g = DuneDash::seeded(5);
        g.handle_key(KeyCode::Up);
        while !g.over {
            g.update(0.05);
        }
        let score = g.score();
        assert!(score > 0 && g.best == score);
        let distance = g.distance;
        g.update(0.2);
        assert_eq!(g.distance, distance, "the world stops");
        g.handle_key(KeyCode::Up);
        assert!(g.over, "too soon to run again");
        g.update(GRACE);
        g.handle_key(KeyCode::Up);
        assert!(!g.over && g.started && g.distance == 0.0, "a new run");
        assert_eq!(g.best, score);
        g.handle_key(KeyCode::Char('r'));
        assert!(!g.started && g.best == score, "r waits for a jump");
    }

    #[test]
    fn pausing_stops_the_world() {
        let mut g = DuneDash::seeded(2);
        g.handle_key(KeyCode::Up);
        g.update(0.2);
        g.handle_key(KeyCode::Char('p'));
        let (x, y) = (g.distance, g.y);
        g.update(1.0);
        g.handle_key(KeyCode::Up);
        g.handle_key(KeyCode::Down);
        assert_eq!((g.distance, g.y, g.ducking()), (x, y, false));
        g.handle_key(KeyCode::Char('p'));
        g.update(0.1);
        assert!(g.distance > x);
    }

    #[test]
    fn the_run_speeds_up_to_a_limit() {
        let mut g = lone(Kind::Shard, START_SPEED, f32::INFINITY);
        g.update(10.0);
        assert!(g.speed > START_SPEED + 5.0);
        g.update(200.0);
        assert_eq!(g.speed, MAX_SPEED);
    }

    #[test]
    fn drones_come_only_after_a_while() {
        for seed in 1..20 {
            let g = DuneDash::seeded(seed);
            assert!(g.obstacles.iter().all(|o| o.kind.lift() == 0.0));
            assert!(g.obstacles[0].x == FIRST && g.obstacles.windows(2).all(|w| w[0].x < w[1].x));
        }
    }

    /// The library card's rover runs on and on, through every kind of
    /// obstacle up to full speed, so the gaps leave time to land and jump
    /// again.
    #[test]
    fn the_autopilot_survives_long_runs() {
        for seed in 1..=8 {
            let mut g = DuneDash::seeded(seed);
            g.started = true;
            let mut kinds = Vec::new();
            for _ in 0..(150.0 / 0.04) as usize {
                if let Some(key) = g.autopilot() {
                    g.handle_key(key);
                }
                g.update(0.04);
                kinds.extend(g.obstacles.iter().map(|o| o.kind));
                assert!(!g.over, "seed {seed} crashed at {}", g.distance);
            }
            assert_eq!(g.speed, MAX_SPEED);
            for kind in [Kind::Shard, Kind::Spire, Kind::Cluster, Kind::LowDrone, Kind::HighDrone] {
                assert!(kinds.contains(&kind), "seed {seed} never met {kind:?}");
            }
        }
    }
}
