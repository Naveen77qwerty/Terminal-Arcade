//! Maze Chase: clear an arcade maze of pellets while ghosts hunt you.
//!
//! Every maze is new: corridors one tile wide run between solid blocks of
//! wall, the two halves mirror each other, there are no dead ends, and side
//! tunnels wrap round from one edge to the other. The ghosts wait in a house
//! in the middle and come out one at a time, each hunting in its own way. A
//! power pellet turns the tables for a few seconds: the ghosts retrace their
//! steps and flee, and one you catch goes home as an eye. Clear the maze and
//! the next round deals a new one.
//!
//! Tiles are (x, y), each wall or open.

use std::collections::VecDeque;
use std::time::{SystemTime, UNIX_EPOCH};

use crossterm::event::KeyCode;

use super::Level;

/// The maze in tiles: odd in width so it mirrors about its middle column.
pub const WIDTH: usize = 21;
pub const HEIGHT: usize = 14;
pub const LIVES: u8 = 3;
/// Seconds a power pellet scares the ghosts for.
pub const POWER: f32 = 7.0;
/// Seconds the maze stands still after the player is caught.
pub const CAUGHT: f32 = 1.5;
/// Seconds between clearing a maze and the next round.
pub const CLEARED: f32 = 2.0;
/// Seconds a ghost's points stay on screen after it is caught.
pub const BONUS: f32 = 1.0;
/// Seconds to cross one tile.
const PLAYER_STEP: f32 = 0.15;
/// Ghosts move at a pace set by the difficulty: slower than the player on
/// Easy, a little slower on Normal, and a little faster on Hard. Scared
/// ghosts take this much longer a tile; eyes always hurry.
const GHOST_STEP: [f32; 3] = [0.25, 0.18, 0.14];
const SCARED_SLOWER: f32 = 1.6;
const EYES_STEP: f32 = 0.06;
/// Seconds into a round the first ghost leaves home, and between the rest.
const FIRST_OUT: f32 = 1.0;
const NEXT_OUT: f32 = 2.0;
/// How close, in tiles, a ghost and the player have to come to touch.
const TOUCH: f32 = 0.6;
/// The most time simulated in one go, so nothing moves far enough at once to
/// pass through anything.
const TICK: f32 = 0.02;
/// Tiles a ghost remembers, to retrace when scared.
const TRAIL: usize = 15;
const PELLET_POINTS: u32 = 10;
const POWER_POINTS: u32 = 50;
/// Points for the first ghost caught on one power pellet; each next one is
/// worth double, up to eight times as much.
const GHOST_POINTS: u32 = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    pub const ALL: [Dir; 4] = [Dir::Up, Dir::Left, Dir::Down, Dir::Right];

    /// The change in x and y for one step this way.
    pub fn step(self) -> (isize, isize) {
        match self {
            Dir::Up => (0, -1),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }

    pub fn back(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }
}

/// How winding a maze is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Complexity {
    Simple,
    Classic,
    Twisty,
    Labyrinth,
}

impl Complexity {
    /// The least and most tiles from one corridor to the next (the blocks of
    /// wall between are a tile thinner), the chance in percent of taking out
    /// each corridor to join the blocks either side into a bigger shape, and
    /// how many side tunnels.
    fn plan(self) -> (usize, usize, usize, usize) {
        match self {
            Complexity::Simple => (3, 4, 70, 1),
            Complexity::Classic => (2, 3, 40, 1),
            Complexity::Twisty => (2, 3, 25, 2),
            Complexity::Labyrinth => (2, 3, 15, 2),
        }
    }
}

/// How a ghost hunts the player when not scared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hunt {
    /// Takes the shortest path to the player.
    Chaser,
    /// Heads for where the player will be four tiles on.
    Ambusher,
    /// Comes at the player from the side away from the nearest other ghost.
    Flanker,
    /// Mixes chasing, ambushing, spreading out and wandering at random.
    Wanderer,
    /// Heads straight for the player as the crow flies, walls or not.
    Greedy,
    /// Heads for where the player will be two tiles on.
    Predictor,
}

impl Hunt {
    /// In the order ghosts take them.
    pub const ALL: [Hunt; 6] = [Hunt::Chaser, Hunt::Ambusher, Hunt::Flanker, Hunt::Wanderer, Hunt::Greedy, Hunt::Predictor];

    pub fn name(self) -> &'static str {
        match self {
            Hunt::Chaser => "Chaser",
            Hunt::Ambusher => "Ambusher",
            Hunt::Flanker => "Flanker",
            Hunt::Wanderer => "Wanderer",
            Hunt::Greedy => "Greedy",
            Hunt::Predictor => "Predictor",
        }
    }
}

/// The choices a game starts with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub maze: Complexity,
    /// How fast the ghosts move.
    pub level: Level,
    pub ghosts: usize,
    /// The share of the maze's paths that start with a pellet, in percent.
    pub percent: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self { maze: Complexity::Classic, level: Level::Normal, ghosts: 4, percent: 100 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pellet {
    Small,
    Power,
}

/// Something that moves tile to tile. It is on its way from `from` to `at`,
/// heading `dir`, `elapsed` seconds into a step that takes `step`; standing
/// still, `from` is `at`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mover {
    pub at: (usize, usize),
    pub from: (usize, usize),
    pub dir: Dir,
    elapsed: f32,
    step: f32,
}

impl Mover {
    fn standing(at: (usize, usize), dir: Dir) -> Self {
        Self { at, from: at, dir, elapsed: 0.0, step: 1.0 }
    }

    /// Where it is in tiles, part way along its step while moving. In a
    /// tunnel this runs off the edge of the maze, below 0 or past its width.
    pub fn pos(&self) -> (f32, f32) {
        if self.from == self.at {
            return (self.at.0 as f32, self.at.1 as f32);
        }
        let p = (self.elapsed / self.step).min(1.0);
        let (dx, dy) = self.dir.step();
        (self.from.0 as f32 + dx as f32 * p, self.from.1 as f32 + dy as f32 * p)
    }

    /// Whether it is standing or has finished its step, and so is ready for
    /// the next.
    fn ready(&self) -> bool {
        self.from == self.at || self.elapsed >= self.step
    }

    /// Set off for the tile `to`, next to `at`. Time left over from the step
    /// just finished counts toward this one.
    fn go(&mut self, to: (usize, usize), dir: Dir, step: f32) {
        let carry = if self.from == self.at { 0.0 } else { (self.elapsed - self.step).max(0.0) };
        (self.from, self.at, self.dir, self.elapsed, self.step) = (self.at, to, dir, carry, step);
    }

    fn stop(&mut self) {
        self.from = self.at;
    }

    /// Head back the way it came, from wherever it is between the tiles.
    fn turn_back(&mut self) {
        if self.from != self.at {
            std::mem::swap(&mut self.from, &mut self.at);
            self.elapsed = (self.step - self.elapsed).max(0.0);
        }
        self.dir = self.dir.back();
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    /// Waiting in the house until this many seconds into the round.
    Home(f32),
    Hunting,
    /// Caught while scared: only its eye, on its way home.
    Eyes,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ghost {
    pub mover: Mover,
    pub mode: Mode,
    /// Set by a power pellet; cleared when it wears off or the ghost is caught.
    pub scared: bool,
    pub hunt: Hunt,
    /// The tiles it last reached, newest last, to retrace when scared.
    trail: VecDeque<(usize, usize)>,
}

/// Points for a caught ghost, shown where it was caught for a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bonus {
    pub at: (f32, f32),
    pub points: u32,
    /// Seconds since it was scored.
    pub age: f32,
}

/// A corridor between two crossings of the lines a maze is laid out on.
type Edge = ((usize, usize), (usize, usize));
/// The tile next to one, a given way, that some mover can reach.
type Neighbour = fn(&MazeChase, (usize, usize), Dir) -> Option<(usize, usize)>;

pub struct MazeChase {
    pub settings: Settings,
    /// Whether each tile is a wall, by row then column.
    pub walls: Vec<Vec<bool>>,
    /// The tiles inside the ghosts' house, and its door: ghosts leave through
    /// it and eyes come back in, but the player can never pass.
    pub house: Vec<(usize, usize)>,
    pub door: Option<(usize, usize)>,
    pub pellets: Vec<Vec<Option<Pellet>>>,
    /// Pellets left, of the maze's total.
    pub left: usize,
    pub total: usize,
    pub player: Mover,
    pub ghosts: Vec<Ghost>,
    /// Where eyes go to come back to life, in the middle of the house.
    pub home: (usize, usize),
    /// Where the player starts, just below the house.
    pub start: (usize, usize),
    pub score: u32,
    pub lives: u8,
    pub round: u32,
    /// Seconds of power left.
    pub power: f32,
    /// Seconds since the player was caught, while the maze stands still.
    pub caught: Option<f32>,
    /// Seconds since the maze was cleared, until the next round.
    pub cleared: Option<f32>,
    pub over: bool,
    pub paused: bool,
    /// The last ghost caught, while its points show.
    pub bonus: Option<Bonus>,
    /// The way the player last steered. Nothing moves until they first do.
    want: Option<Dir>,
    /// Seconds since the round began.
    clock: f32,
    /// Ghosts caught on the current power pellet.
    chain: u32,
    /// The tile just outside the door, where ghosts leaving the house head.
    exit: (usize, usize),
    /// Steps from each tile to the player, to home, and to the way out.
    to_player: Vec<u32>,
    to_home: Vec<u32>,
    to_exit: Vec<u32>,
    seed: u64,
}

impl Default for MazeChase {
    fn default() -> Self {
        Self::new(Settings::default())
    }
}

impl MazeChase {
    /// A new game in a random maze of the usual size.
    pub fn new(settings: Settings) -> Self {
        let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
        Self::seeded(WIDTH, HEIGHT, settings, seed)
    }

    /// The game `seed` makes in a maze about `w`×`h` tiles. An even width is
    /// cut to the odd number below it; mazes under 15 wide have no house.
    pub fn seeded(w: usize, h: usize, settings: Settings, seed: u64) -> Self {
        let w = w.max(7);
        let (w, h) = (w - (1 - w % 2), h.max(5));
        let mut game = Self {
            settings,
            walls: vec![vec![true; w]; h],
            house: Vec::new(),
            door: None,
            pellets: vec![vec![None; w]; h],
            left: 0,
            total: 0,
            player: Mover::standing((0, 0), Dir::Left),
            ghosts: Vec::new(),
            home: (0, 0),
            start: (0, 0),
            score: 0,
            lives: LIVES,
            round: 1,
            power: 0.0,
            caught: None,
            cleared: None,
            over: false,
            paused: false,
            bonus: None,
            want: None,
            clock: 0.0,
            chain: 0,
            exit: (0, 0),
            to_player: Vec::new(),
            to_home: Vec::new(),
            to_exit: Vec::new(),
            // Spread out seeds that differ in only a bit or two.
            seed: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
        };
        game.build();
        game.new_round();
        game
    }

    /// A new game with the same settings, in a new maze.
    pub fn reset(&mut self) {
        let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
        *self = Self::seeded(self.width(), self.height(), self.settings, seed);
    }

    pub fn width(&self) -> usize {
        self.walls[0].len()
    }

    pub fn height(&self) -> usize {
        self.walls.len()
    }

    /// Whether the round is waiting for the player to steer before it begins.
    pub fn ready(&self) -> bool {
        self.want.is_none() && self.caught.is_none() && self.cleared.is_none() && !self.over
    }

    pub fn handle_key(&mut self, key: KeyCode) {
        let dir = match key {
            KeyCode::Char('r' | 'R') => return self.reset(),
            KeyCode::Char(' ') => {
                if !self.over && self.cleared.is_none() {
                    self.paused = !self.paused;
                }
                return;
            }
            KeyCode::Up | KeyCode::Char('w' | 'k') => Dir::Up,
            KeyCode::Down | KeyCode::Char('s' | 'j') => Dir::Down,
            KeyCode::Left | KeyCode::Char('a' | 'h') => Dir::Left,
            KeyCode::Right | KeyCode::Char('d' | 'l') => Dir::Right,
            _ => return,
        };
        if !self.paused && !self.over && self.cleared.is_none() {
            self.steer(dir);
        }
    }

    /// Turn the player this way as soon as there is an opening. Turning
    /// back happens at once, even between tiles.
    pub fn steer(&mut self, dir: Dir) {
        self.want = Some(dir);
        if self.player.from != self.player.at && dir == self.player.dir.back() {
            self.player.turn_back();
        }
    }

    /// Run the game on by `dt` seconds.
    pub fn update(&mut self, mut dt: f32) {
        while dt > 0.0 && !self.paused && !self.over {
            let tick = dt.min(TICK);
            self.tick(tick);
            dt -= tick;
        }
    }

    fn tick(&mut self, dt: f32) {
        if let Some(t) = self.cleared.as_mut() {
            *t += dt;
            if *t >= CLEARED {
                self.next_maze();
            }
            return;
        }
        if let Some(t) = self.caught.as_mut() {
            *t += dt;
            if *t >= CAUGHT {
                if self.lives == 0 {
                    self.over = true;
                } else {
                    self.new_round();
                }
            }
            return;
        }
        if self.want.is_none() {
            return;
        }
        self.clock += dt;
        if self.power > 0.0 {
            self.power -= dt;
            if self.power <= 0.0 {
                self.power = 0.0;
                self.ghosts.iter_mut().for_each(|g| g.scared = false);
            }
        }
        if let Some(b) = self.bonus.as_mut() {
            b.age += dt;
            if b.age >= BONUS {
                self.bonus = None;
            }
        }
        self.move_player(dt);
        if self.cleared.is_some() {
            return;
        }
        for i in 0..self.ghosts.len() {
            self.move_ghost(i, dt);
        }
        self.touch();
    }

    /// The next round, in a new maze, keeping the score and lives.
    fn next_maze(&mut self) {
        self.round += 1;
        self.build();
        self.new_round();
    }

    /// Everyone back to the start, with the pellets as they are.
    fn new_round(&mut self) {
        self.player = Mover::standing(self.start, Dir::Left);
        // Ghosts wait side by side in the house, the first in the middle.
        let spot = |i: usize| match self.house.len() {
            0 => self.home,
            n => self.house[[n / 2, 0, n - 1][i % 3]],
        };
        self.ghosts = (0..self.settings.ghosts)
            .map(|i| Ghost {
                mover: Mover::standing(spot(i), Dir::Up),
                mode: Mode::Home(FIRST_OUT + NEXT_OUT * i as f32),
                scared: false,
                hunt: Hunt::ALL[i % Hunt::ALL.len()],
                trail: VecDeque::new(),
            })
            .collect();
        (self.want, self.clock, self.power, self.chain) = (None, 0.0, 0.0, 0);
        (self.caught, self.cleared, self.bonus) = (None, None, None);
        self.to_player = self.distances(self.start);
    }

    fn move_player(&mut self, dt: f32) {
        self.player.elapsed += dt;
        if !self.player.ready() {
            return;
        }
        let at = self.player.at;
        if self.player.from != at {
            self.to_player = self.distances(at);
        }
        self.eat(at);
        let way = [self.want, Some(self.player.dir)].into_iter().flatten().find_map(|d| Some((d, self.next(at, d)?)));
        match way {
            Some((d, to)) => self.player.go(to, d, PLAYER_STEP),
            None => self.player.stop(),
        }
    }

    fn eat(&mut self, (x, y): (usize, usize)) {
        let Some(pellet) = self.pellets[y][x].take() else {
            return;
        };
        self.left -= 1;
        if self.left == 0 {
            self.cleared = Some(0.0);
        }
        if pellet == Pellet::Small {
            self.score += PELLET_POINTS;
            return;
        }
        self.score += POWER_POINTS;
        (self.power, self.chain) = (POWER, 0);
        for g in self.ghosts.iter_mut().filter(|g| g.mode != Mode::Eyes) {
            // Hunters turn tail when the power starts, to retrace their steps.
            if !g.scared && g.mode == Mode::Hunting {
                g.mover.turn_back();
            }
            g.scared = true;
        }
    }

    fn move_ghost(&mut self, i: usize, dt: f32) {
        let g = &mut self.ghosts[i];
        match g.mode {
            Mode::Home(out) if self.clock < out => return,
            Mode::Home(_) => g.mode = Mode::Hunting,
            _ => {}
        }
        g.mover.elapsed += dt;
        if !g.mover.ready() {
            return;
        }
        let (at, mode, scared, dir) = (g.mover.at, g.mode, g.scared, g.mover.dir);
        if mode == Mode::Eyes && at == self.home {
            self.ghosts[i].mode = Mode::Hunting;
            return;
        }
        let inside = self.in_house(at);
        if mode == Mode::Hunting && !scared && !inside {
            let trail = &mut self.ghosts[i].trail;
            if trail.back() != Some(&at) {
                trail.push_back(at);
            }
            if trail.len() > TRAIL {
                trail.pop_front();
            }
        }
        // Once out, only eyes may go back in through the door.
        let mut ways: Vec<(Dir, (usize, usize))> = Dir::ALL
            .into_iter()
            .filter_map(|d| Some((d, self.step(at, d)?)))
            .filter(|&(_, t)| inside || mode == Mode::Eyes || !self.in_house(t))
            .collect();
        // Out in the maze ghosts never turn back of their own accord unless
        // they must; eyes take the shortest way home whichever way it is.
        if mode != Mode::Eyes && !inside && ways.len() > 1 {
            ways.retain(|&(d, _)| d != dir.back());
        }
        if ways.is_empty() {
            return;
        }
        let w = self.width();
        let nearest = |map: &[u32]| *ways.iter().min_by_key(|&&(_, (x, y))| map[y * w + x]).unwrap();
        let way = if mode == Mode::Eyes {
            nearest(&self.to_home)
        } else if inside {
            nearest(&self.to_exit)
        } else if scared {
            self.flee(i, at, &ways)
        } else {
            self.hunt(i, &ways)
        };
        let step = match (mode, scared) {
            (Mode::Eyes, _) => EYES_STEP,
            (_, true) => self.ghost_step() * SCARED_SLOWER,
            _ => self.ghost_step(),
        };
        self.ghosts[i].mover.go(way.1, way.0, step);
    }

    /// A scared ghost first retraces its steps, then runs from the player.
    fn flee(&mut self, i: usize, at: (usize, usize), ways: &[(Dir, (usize, usize))]) -> (Dir, (usize, usize)) {
        let trail = &mut self.ghosts[i].trail;
        while trail.back() == Some(&at) {
            trail.pop_back();
        }
        if let Some(&back) = trail.back()
            && let Some(&way) = ways.iter().find(|&&(_, t)| t == back)
        {
            trail.pop_back();
            return way;
        }
        trail.clear();
        let w = self.width();
        *ways.iter().max_by_key(|&&(_, (x, y))| self.to_player[y * w + x]).unwrap()
    }

    /// The way a hunting ghost takes, by how it hunts.
    fn hunt(&mut self, i: usize, ways: &[(Dir, (usize, usize))]) -> (Dir, (usize, usize)) {
        let w = self.width();
        let player = self.player.at;
        let by_path = |g: &Self, target: (usize, usize)| {
            let own;
            let map = if target == player {
                &g.to_player
            } else {
                own = g.distances(target);
                &own
            };
            *ways.iter().min_by_key(|&&(_, (x, y))| map[y * w + x]).unwrap()
        };
        let as_the_crow_flies = |(tx, ty): (f32, f32)| {
            let far = |&&(_, (x, y)): &&(Dir, (usize, usize))| (x as f32 - tx).powi(2) + (y as f32 - ty).powi(2);
            *ways.iter().min_by(|a, b| far(a).total_cmp(&far(b))).unwrap()
        };
        let mut hunt = self.ghosts[i].hunt;
        if hunt == Hunt::Wanderer {
            match self.random() % 4 {
                0 => hunt = Hunt::Chaser,
                1 => hunt = Hunt::Ambusher,
                2 => return ways[self.random() % ways.len()],
                // Keep away from the other ghosts, to cover more of the maze.
                _ => {
                    let others: Vec<(f32, f32)> = self.out_hunting().filter(|&j| j != i).map(|j| self.ghosts[j].mover.pos()).collect();
                    let spread = |&&(_, (x, y)): &&(Dir, (usize, usize))| {
                        others.iter().map(|o| ((x as f32 - o.0).abs() + (y as f32 - o.1).abs()) as u32).sum::<u32>()
                    };
                    return *ways.iter().max_by_key(spread).unwrap();
                }
            }
        }
        match hunt {
            Hunt::Ambusher => by_path(self, self.ahead(4)),
            Hunt::Predictor => by_path(self, self.ahead(2)),
            Hunt::Greedy => as_the_crow_flies((player.0 as f32, player.1 as f32)),
            Hunt::Flanker => match self.flank_point(i) {
                Some(point) => as_the_crow_flies(point),
                None => by_path(self, player),
            },
            Hunt::Chaser | Hunt::Wanderer => by_path(self, player),
        }
    }

    /// The tile the player will reach `n` steps on if they keep going.
    fn ahead(&self, n: usize) -> (usize, usize) {
        let mut at = self.player.at;
        for _ in 0..n {
            match self.next(at, self.player.dir) {
                Some(t) => at = t,
                None => break,
            }
        }
        at
    }

    /// The spot on the far side of the player from the nearest other ghost
    /// out hunting, so the two close in from both sides.
    fn flank_point(&self, i: usize) -> Option<(f32, f32)> {
        let (px, py) = (self.player.at.0 as f32, self.player.at.1 as f32);
        let away = |(x, y): (f32, f32)| (x - px).abs() + (y - py).abs();
        let other = self
            .out_hunting()
            .filter(|&j| j != i)
            .map(|j| self.ghosts[j].mover.pos())
            .min_by(|&a, &b| away(a).total_cmp(&away(b)))?;
        Some((2.0 * px - other.0, 2.0 * py - other.1))
    }

    /// The ghosts out in the maze hunting, unscared.
    fn out_hunting(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.ghosts.len()).filter(|&j| {
            let g = &self.ghosts[j];
            g.mode == Mode::Hunting && !g.scared && !self.in_house(g.mover.at)
        })
    }

    /// A ghost out hunting that touches the player is caught if scared, and
    /// catches them if not. Ghosts at home, and eyes, are harmless.
    fn touch(&mut self) {
        let (px, py) = self.player.pos();
        let w = self.width() as f32;
        // Across the maze the short way, which may be round through a tunnel.
        let across = |d: f32| d.abs().min(w - d.abs());
        for i in 0..self.ghosts.len() {
            let g = &self.ghosts[i];
            let (gx, gy) = g.mover.pos();
            if g.mode != Mode::Hunting || across(px - gx) + (py - gy).abs() >= TOUCH {
                continue;
            }
            if g.scared {
                let points = GHOST_POINTS << self.chain.min(3);
                self.score += points;
                self.chain += 1;
                self.bonus = Some(Bonus { at: (gx, gy), points, age: 0.0 });
                self.ghosts[i].mode = Mode::Eyes;
                self.ghosts[i].scared = false;
            } else {
                self.lives -= 1;
                self.caught = Some(0.0);
                return;
            }
        }
    }

    /// Seconds a hunting ghost takes to cross a tile.
    pub fn ghost_step(&self) -> f32 {
        GHOST_STEP[self.settings.level as usize]
    }

    /// Whether a tile is inside the house or its door.
    pub fn in_house(&self, at: (usize, usize)) -> bool {
        self.door == Some(at) || self.house.contains(&at)
    }

    /// The open tile next to `at` this way, wrapping round through tunnels.
    fn step(&self, (x, y): (usize, usize), d: Dir) -> Option<(usize, usize)> {
        let (w, h) = (self.width() as isize, self.height() as isize);
        let (dx, dy) = d.step();
        let (nx, ny) = ((x as isize + dx).rem_euclid(w) as usize, y as isize + dy);
        (ny >= 0 && ny < h && !self.walls[ny as usize][nx]).then_some((nx, ny as usize))
    }

    /// The tile next to `at` this way that the player can move to.
    pub fn next(&self, at: (usize, usize), d: Dir) -> Option<(usize, usize)> {
        self.step(at, d).filter(|&t| !self.in_house(t))
    }

    /// Steps the player would take from `from` to every tile, `u32::MAX`
    /// where they cannot go, row by row.
    pub fn distances(&self, from: (usize, usize)) -> Vec<u32> {
        self.spread(from, Self::next)
    }

    /// Steps from `from` to every tile by any open tile, the house included.
    fn ghost_distances(&self, from: (usize, usize)) -> Vec<u32> {
        self.spread(from, Self::step)
    }

    fn spread(&self, from: (usize, usize), next: Neighbour) -> Vec<u32> {
        let w = self.width();
        let mut dist = vec![u32::MAX; w * self.height()];
        dist[from.1 * w + from.0] = 0;
        let mut queue = VecDeque::from([from]);
        while let Some(at) = queue.pop_front() {
            let d = dist[at.1 * w + at.0];
            for dir in Dir::ALL {
                if let Some((x, y)) = next(self, at, dir)
                    && dist[y * w + x] == u32::MAX
                {
                    dist[y * w + x] = d + 1;
                    queue.push_back((x, y));
                }
            }
        }
        dist
    }

    /// Lay out a new maze. Corridors run along lines across and down it at
    /// random spacings, mirrored left to right, and some are taken out to
    /// join the blocks between them into bigger shapes, as long as every
    /// crossing keeps two ways out and all stay joined up. Then come the
    /// house, the tunnels and the pellets.
    fn build(&mut self) {
        let (w, h) = (self.width(), self.height());
        let (lo, hi, cut, tunnels) = self.settings.maze.plan();
        self.walls = vec![vec![true; w]; h];
        self.pellets = vec![vec![None; w]; h];
        (self.house, self.door) = (Vec::new(), None);
        let cx = w / 2;
        // The house fills a block five tiles wide and three tall about the
        // middle, with corridors along its top and bottom. Rows of corridor
        // above and below it must not come out a tile apart.
        let mut tops: Vec<usize> = (1..h).filter(|&y| w >= 15 && (y == 1 || y >= 3) && (y + 4 == h - 2 || y + 6 <= h - 2)).collect();
        let house = (!tops.is_empty()).then(|| {
            tops.sort_by_key(|&y| (y + 2).abs_diff((h - 1) / 2));
            tops[self.random() % tops.len().min(3)]
        });
        let last = if house.is_some() { cx - 3 } else { cx };
        let mut xs = vec![1];
        for gap in self.compose(last - 1, lo, hi) {
            xs.push(xs[xs.len() - 1] + gap);
        }
        let right: Vec<usize> = xs.iter().rev().map(|&x| w - 1 - x).filter(|&x| x != cx).collect();
        xs.extend(right);
        let mut ys = vec![1];
        let bands = match house {
            Some(top) => vec![(1, top), (top + 4, h - 2)],
            None => vec![(1, h - 2)],
        };
        for (from, to) in bands {
            if ys[ys.len() - 1] != from {
                ys.push(from);
            }
            for gap in self.compose(to - from, lo, hi) {
                ys.push(ys[ys.len() - 1] + gap);
            }
        }
        let (nx, ny) = (xs.len(), ys.len());
        let mut edges: Vec<Edge> = Vec::new();
        for j in 0..ny {
            for i in 0..nx {
                if i + 1 < nx {
                    edges.push(((i, j), (i + 1, j)));
                }
                if j + 1 < ny {
                    edges.push(((i, j), (i, j + 1)));
                }
            }
        }
        let flip = |(a, b): Edge| {
            let (a, b) = ((nx - 1 - a.0, a.1), (nx - 1 - b.0, b.1));
            (a.min(b), a.max(b))
        };
        let mirrors: Vec<usize> = edges.iter().map(|&e| edges.iter().position(|&f| f == flip(e)).unwrap()).collect();
        // The corridors along the house's top and bottom always stay.
        let guarded = |((i, j), (i2, j2)): Edge| match house {
            Some(top) => j == j2 && xs[i] == cx - 3 && xs[i2] == cx + 3 && (ys[j] == top || ys[j] == top + 4),
            None => false,
        };
        let mut tunnel_rows: Vec<usize> = (1..ny - 1).collect();
        self.shuffle(&mut tunnel_rows);
        tunnel_rows.truncate(tunnels);
        let mut kept = vec![true; edges.len()];
        let mut order: Vec<usize> = (0..edges.len()).filter(|&e| e <= mirrors[e] && !guarded(edges[e])).collect();
        self.shuffle(&mut order);
        for e in order {
            if self.random() % 100 >= cut {
                continue;
            }
            (kept[e], kept[mirrors[e]]) = (false, false);
            if !joined_up(&edges, &kept, nx, ny, &tunnel_rows) {
                (kept[e], kept[mirrors[e]]) = (true, true);
            }
        }
        for (&((i, j), (i2, j2)), _) in edges.iter().zip(&kept).filter(|&(_, &k)| k) {
            for row in &mut self.walls[ys[j]..=ys[j2]] {
                row[xs[i]..=xs[i2]].fill(false);
            }
        }
        for &j in &tunnel_rows {
            (self.walls[ys[j]][0], self.walls[ys[j]][w - 1]) = (false, false);
        }
        match house {
            Some(top) => {
                self.house = (cx - 1..=cx + 1).map(|x| (x, top + 2)).collect();
                self.walls[top + 2][cx - 1..=cx + 1].fill(false);
                self.door = Some((cx, top + 1));
                self.walls[top + 1][cx] = false;
                (self.home, self.exit, self.start) = ((cx, top + 2), (cx, top), (cx, top + 4));
            }
            // Without a house, ghosts start at the top and the player at the
            // bottom.
            None => (self.home, self.exit, self.start) = ((cx, 1), (cx, 1), (cx, h - 2)),
        }
        self.scatter();
        self.to_home = self.ghost_distances(self.home);
        self.to_exit = self.ghost_distances(self.exit);
    }

    /// Split `len` tiles into gaps of `lo` to `hi`, in random order, never
    /// leaving a gap of one. One may come out below `lo`.
    fn compose(&mut self, len: usize, lo: usize, hi: usize) -> Vec<usize> {
        let (mut parts, mut rem) = (Vec::new(), len);
        while rem > hi {
            let mut gap = lo + self.random() % (hi - lo + 1);
            if rem - gap == 1 {
                gap += 1;
            }
            parts.push(gap);
            rem -= gap;
        }
        if rem > 0 {
            parts.push(rem);
        }
        self.shuffle(&mut parts);
        parts
    }

    /// Lay pellets on `percent` of the open tiles outside the house, mirrored
    /// like the maze, and a power pellet in each corner. The player's start
    /// and the tunnel mouths stay clear.
    fn scatter(&mut self) {
        let w = self.width();
        for y in 0..self.height() {
            for x in 1..=w / 2 {
                let free = !self.walls[y][x] && !self.in_house((x, y)) && (x, y) != self.start;
                if free && (self.random() % 100) < self.settings.percent as usize {
                    self.pellets[y][x] = Some(Pellet::Small);
                    self.pellets[y][w - 1 - x] = Some(Pellet::Small);
                }
            }
        }
        let (r, b) = (w - 2, self.height() - 2);
        for (x, y) in [(1, 1), (r, 1), (1, b), (r, b)] {
            self.pellets[y][x] = Some(Pellet::Power);
        }
        self.total = self.pellets.iter().flatten().flatten().count();
        self.left = self.total;
    }

    fn shuffle<T>(&mut self, items: &mut [T]) {
        for k in (1..items.len()).rev() {
            let r = self.random() % (k + 1);
            items.swap(k, r);
        }
    }

    fn random(&mut self) -> usize {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed as usize
    }
}

/// Whether the corridors kept between the crossings of an `nx`×`ny` grid of
/// lines leave every crossing at least two ways out, so there are no dead
/// ends, and join them all up. A tunnel joins the two ends of its row.
fn joined_up(edges: &[Edge], kept: &[bool], nx: usize, ny: usize, tunnels: &[usize]) -> bool {
    let index = |(i, j): (usize, usize)| j * nx + i;
    let mut links: Vec<Vec<usize>> = vec![Vec::new(); nx * ny];
    let tunnels = tunnels.iter().map(|&j| ((0, j), (nx - 1, j)));
    for (a, b) in edges.iter().zip(kept).filter(|&(_, &k)| k).map(|(&e, _)| e).chain(tunnels) {
        links[index(a)].push(index(b));
        links[index(b)].push(index(a));
    }
    if links.iter().any(|l| l.len() < 2) {
        return false;
    }
    let mut seen = vec![false; nx * ny];
    let mut stack = vec![0];
    seen[0] = true;
    while let Some(n) = stack.pop() {
        for &m in &links[n] {
            if !seen[m] {
                seen[m] = true;
                stack.push(m);
            }
        }
    }
    seen.into_iter().all(|s| s)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAZES: [Complexity; 4] = [Complexity::Simple, Complexity::Classic, Complexity::Twisty, Complexity::Labyrinth];

    fn game(ghosts: usize, seed: u64) -> MazeChase {
        MazeChase::seeded(WIDTH, HEIGHT, Settings { ghosts, ..Settings::default() }, seed)
    }

    /// Mazes of every complexity.
    fn mazes() -> impl Iterator<Item = MazeChase> {
        MAZES.into_iter().flat_map(|maze| (1..=15).map(move |s| MazeChase::seeded(WIDTH, HEIGHT, Settings { maze, ..Settings::default() }, s)))
    }

    /// Run the game on in frame-sized steps.
    fn run(g: &mut MazeChase, seconds: f32) {
        for _ in 0..(seconds / 0.033).round() as usize {
            g.update(0.033);
        }
    }

    /// Start the round with the player standing still at the start, facing
    /// the house door they cannot go through.
    fn hold_still(g: &mut MazeChase) {
        g.player = Mover::standing(g.start, Dir::Up);
        g.want = Some(Dir::Up);
    }

    /// A ghost sent out hunting from `at`, facing `dir`.
    fn ghost_at(g: &mut MazeChase, i: usize, at: (usize, usize), dir: Dir) {
        g.ghosts[i].mover = Mover::standing(at, dir);
        g.ghosts[i].mode = Mode::Hunting;
    }

    fn open(g: &MazeChase) -> Vec<(usize, usize)> {
        (0..g.height()).flat_map(|y| (0..g.width()).map(move |x| (x, y))).filter(|&(x, y)| !g.walls[y][x]).collect()
    }

    fn exits(g: &MazeChase, at: (usize, usize)) -> usize {
        Dir::ALL.into_iter().filter(|&d| g.next(at, d).is_some()).count()
    }

    #[test]
    fn mazes_are_framed_mirrored_and_joined_up() {
        for g in mazes() {
            let (w, h) = (g.width(), g.height());
            assert_eq!((w, h), (WIDTH, HEIGHT));
            for (y, row) in g.walls.iter().enumerate() {
                for (x, &wall) in row.iter().enumerate() {
                    assert_eq!(wall, row[w - 1 - x], "mirrored");
                    if !wall {
                        assert!(y > 0 && y < h - 1, "framed top and bottom");
                        assert!(x > 0 && x < w - 1 || !row[1], "framed at the sides but for tunnels into the maze");
                    }
                }
            }
            let reach = g.distances(g.start);
            for (x, y) in open(&g) {
                assert_eq!(reach[y * w + x] == u32::MAX, g.in_house((x, y)), "{x},{y}: the player reaches all but the house");
            }
            let from_exit = g.ghost_distances(g.exit);
            assert!(open(&g).iter().all(|&(x, y)| from_exit[y * w + x] < u32::MAX), "ghosts reach everywhere");
        }
    }

    #[test]
    fn corridors_are_one_tile_wide_with_no_dead_ends() {
        for g in mazes() {
            for (x, y) in open(&g).into_iter().filter(|&t| !g.in_house(t)) {
                assert!(exits(&g, (x, y)) >= 2, "a dead end at {x},{y}");
                let square = x + 1 < g.width() && !g.walls[y][x + 1] && !g.walls[y + 1][x] && !g.walls[y + 1][x + 1];
                assert!(!square, "an open square at {x},{y}");
            }
        }
    }

    #[test]
    fn the_house_has_one_door_only_ghosts_use() {
        for g in mazes() {
            let door = g.door.expect("the usual maze has a house");
            assert_eq!(g.house.len(), 3);
            assert!(g.house.contains(&g.home));
            assert_eq!(g.next(g.exit, Dir::Down), None, "the player cannot go in");
            assert_eq!(g.step(g.exit, Dir::Down), Some(door));
            assert_eq!(g.start, (g.home.0, g.home.1 + 2));
        }
    }

    #[test]
    fn every_maze_is_different() {
        for maze in MAZES {
            let walls: Vec<Vec<Vec<bool>>> = (1..=10).map(|s| MazeChase::seeded(WIDTH, HEIGHT, Settings { maze, ..Settings::default() }, s).walls).collect();
            for (a, x) in walls.iter().enumerate() {
                assert!(walls[a + 1..].iter().all(|y| x != y), "two {maze:?} mazes alike");
            }
        }
    }

    #[test]
    fn complexity_adds_turnings() {
        let turnings = |maze| {
            (1..=15)
                .map(|s| {
                    let g = MazeChase::seeded(WIDTH, HEIGHT, Settings { maze, ..Settings::default() }, s);
                    open(&g).into_iter().filter(|&t| exits(&g, t) >= 3).count()
                })
                .sum::<usize>()
        };
        let counts: Vec<usize> = MAZES.into_iter().map(turnings).collect();
        assert!(counts.windows(2).all(|p| p[0] < p[1]), "junctions by complexity: {counts:?}");
    }

    #[test]
    fn small_mazes_have_no_house() {
        let g = MazeChase::seeded(10, 7, Settings::default(), 3);
        assert_eq!((g.width(), g.door, g.house.len()), (9, None, 0));
        assert!(!g.walls[g.start.1][g.start.0] && !g.walls[g.home.1][g.home.0]);
        assert_ne!(g.start, g.home);
    }

    #[test]
    fn tunnels_wrap_round() {
        let g = game(1, 1);
        let y = (0..g.height()).find(|&y| !g.walls[y][0]).expect("a tunnel");
        assert_eq!(g.next((0, y), Dir::Left), Some((g.width() - 1, y)));
        assert_eq!(g.next((g.width() - 1, y), Dir::Right), Some((0, y)));
    }

    #[test]
    fn pellets_cover_the_chosen_share_of_the_paths() {
        for percent in [25, 50, 75, 100] {
            let g = MazeChase::seeded(WIDTH, HEIGHT, Settings { percent, ..Settings::default() }, 5);
            let paths = open(&g).into_iter().filter(|&t| !g.in_house(t)).count();
            let share = g.total * 100 / paths;
            assert!(share.abs_diff(percent as usize) <= 15, "{percent}%: {share}%");
            let (r, b) = (g.width() - 2, g.height() - 2);
            for (x, y) in [(1, 1), (r, 1), (1, b), (r, b)] {
                assert_eq!(g.pellets[y][x], Some(Pellet::Power), "a power pellet in each corner");
            }
            assert!(g.house.iter().all(|&(x, y)| g.pellets[y][x].is_none()));
        }
    }

    #[test]
    fn nothing_moves_until_the_player_steers() {
        let mut g = game(4, 1);
        assert!(g.ready());
        run(&mut g, 5.0);
        assert_eq!(g.player.at, g.start);
        assert!(g.ghosts.iter().all(|gh| g.in_house(gh.mover.at) && matches!(gh.mode, Mode::Home(_))));
        g.handle_key(KeyCode::Left);
        assert!(!g.ready());
        run(&mut g, FIRST_OUT + 0.5);
        assert_eq!(g.ghosts[0].mode, Mode::Hunting, "the first ghost is out");
        assert!(matches!(g.ghosts[1].mode, Mode::Home(_)), "the next waits its turn");
    }

    #[test]
    fn released_ghosts_leave_by_the_door_and_stay_out() {
        let mut g = game(3, 2);
        // The player waits in a corner, out of the way, as the ghosts come
        // out half a second apart.
        g.player = Mover::standing((1, 1), Dir::Up);
        (g.want, g.pellets[1][1]) = (Some(Dir::Up), None);
        for (i, gh) in g.ghosts.iter_mut().enumerate() {
            gh.mode = Mode::Home(0.5 * (i + 1) as f32);
        }
        let mut out = [false; 3];
        for _ in 0..120 {
            g.update(0.033);
            for (i, gh) in g.ghosts.iter().enumerate() {
                let inside = g.in_house(gh.mover.at);
                assert!(!out[i] || !inside, "a hunter never goes back in");
                out[i] |= !inside;
            }
            if g.caught.is_some() {
                break;
            }
        }
        assert_eq!(out, [true; 3], "all got out");
    }

    #[test]
    fn the_player_eats_along_the_way_and_stops_at_a_wall() {
        // A maze where heading left from the start ends at a wall.
        let walk = |g: &MazeChase| {
            let mut at = g.start;
            while let Some(t) = g.next(at, Dir::Left) {
                if t == g.start {
                    return None;
                }
                at = t;
            }
            Some(at)
        };
        let (mut g, end) = (1..=50).map(|s| game(1, s)).find_map(|g| walk(&g).map(|end| (g, end))).expect("a corridor that ends");
        g.ghosts.clear();
        g.handle_key(KeyCode::Left);
        run(&mut g, 3.0 * PLAYER_STEP);
        let eaten = g.total - g.left;
        assert!(eaten >= 2 && g.score == PELLET_POINTS * eaten as u32, "{eaten} eaten for {}", g.score);
        run(&mut g, 25.0 * PLAYER_STEP);
        assert_eq!((g.player.from, g.player.at), (end, end));
    }

    #[test]
    fn a_turn_waits_for_an_opening() {
        // A maze with a way down three tiles left of the start.
        let mut g = (1..=50).map(|s| game(1, s)).find(|g| !g.walls[g.start.1 + 1][g.start.0 - 3]).expect("a way down");
        g.ghosts.clear();
        let (x, y) = g.start;
        g.handle_key(KeyCode::Left);
        run(&mut g, PLAYER_STEP * 0.5);
        g.handle_key(KeyCode::Down);
        run(&mut g, PLAYER_STEP * 2.0);
        assert_eq!((g.player.dir, g.player.at.1), (Dir::Left, y), "no opening yet");
        run(&mut g, PLAYER_STEP);
        assert_eq!((g.player.from, g.player.at, g.player.dir), ((x - 3, y), (x - 3, y + 1), Dir::Down));
    }

    #[test]
    fn turning_back_is_immediate() {
        let mut g = game(1, 1);
        g.ghosts.clear();
        g.handle_key(KeyCode::Left);
        run(&mut g, PLAYER_STEP * 1.5);
        let (from, at) = (g.player.from, g.player.at);
        g.handle_key(KeyCode::Right);
        assert_eq!((g.player.from, g.player.at, g.player.dir), (at, from, Dir::Right));
    }

    #[test]
    fn ghosts_at_home_are_harmless() {
        let mut g = game(1, 1);
        g.handle_key(KeyCode::Left);
        g.ghosts[0].mover = Mover::standing(g.start, Dir::Up);
        g.update(0.1);
        assert_eq!((g.lives, g.caught), (LIVES, None));
    }

    #[test]
    fn a_ghost_catches_the_player_and_the_round_restarts() {
        let mut g = game(2, 1);
        g.handle_key(KeyCode::Left);
        let start = g.start;
        ghost_at(&mut g, 0, start, Dir::Left);
        g.update(0.02);
        assert_eq!((g.lives, g.caught.is_some()), (LIVES - 1, true));
        let frozen = (g.player, g.ghosts.clone());
        run(&mut g, CAUGHT * 0.5);
        assert_eq!((g.player, g.ghosts.clone()), frozen, "the maze stands still");
        run(&mut g, CAUGHT * 0.6);
        assert_eq!(g.caught, None);
        assert_eq!(g.player.at, g.start);
        assert!(g.ready(), "the next round waits for the player too");
        assert!(g.ghosts.iter().all(|gh| g.in_house(gh.mover.at)));
    }

    #[test]
    fn the_last_life_ends_the_game() {
        let mut g = game(1, 1);
        g.lives = 1;
        g.handle_key(KeyCode::Left);
        let start = g.start;
        ghost_at(&mut g, 0, start, Dir::Left);
        run(&mut g, CAUGHT + 0.1);
        assert!(g.over && g.lives == 0);
        let score = g.score;
        g.handle_key(KeyCode::Up);
        run(&mut g, 1.0);
        assert_eq!(g.score, score, "nothing moves once it is over");
    }

    #[test]
    fn power_pellets_turn_the_tables() {
        let mut g = game(2, 1);
        g.handle_key(KeyCode::Left);
        // The only power pellet is under the player.
        for p in g.pellets.iter_mut().flatten().filter(|p| p.is_some()) {
            *p = Some(Pellet::Small);
        }
        let (x, y) = g.start;
        g.pellets[y][x] = Some(Pellet::Power);
        let exit = g.exit;
        ghost_at(&mut g, 0, exit, Dir::Left);
        ghost_at(&mut g, 1, (1, 1), Dir::Right);
        g.update(0.02);
        assert!(g.power > POWER - 0.1 && g.ghosts.iter().all(|gh| gh.scared));
        assert_eq!(g.score, POWER_POINTS);
        // A scared ghost the player touches is caught and heads home.
        let at = g.player.from;
        g.ghosts[1].mover = Mover::standing(at, Dir::Right);
        g.update(0.02);
        assert_eq!((g.ghosts[1].mode, g.ghosts[1].scared, g.lives), (Mode::Eyes, false, LIVES));
        assert_eq!(g.score, POWER_POINTS + GHOST_POINTS);
        assert_eq!(g.bonus.map(|b| b.points), Some(GHOST_POINTS), "its points show");
        let mut seconds = 0.0;
        while g.ghosts[1].mode == Mode::Eyes {
            g.update(0.02);
            seconds += 0.02;
            assert!(seconds < 10.0, "the eye gets home");
        }
        assert!(!g.ghosts[1].scared, "and the ghost comes back unafraid");
        // With both ghosts kept at home, out of the way, the power runs out.
        let home = g.home;
        for gh in g.ghosts.iter_mut() {
            gh.mover = Mover::standing(home, Dir::Up);
            gh.mode = Mode::Home(f32::MAX);
        }
        run(&mut g, POWER);
        assert!(g.power == 0.0 && g.ghosts.iter().all(|gh| !gh.scared), "the power wears off");
        assert_eq!(g.bonus, None, "and the points are long gone");
    }

    #[test]
    fn scared_ghosts_retrace_their_steps() {
        let mut g = game(1, 4);
        hold_still(&mut g);
        ghost_at(&mut g, 0, (1, 1), Dir::Right);
        let track = |g: &mut MazeChase, seconds: f32| {
            let mut path = vec![g.ghosts[0].mover.at];
            for _ in 0..(seconds / 0.033) as usize {
                g.update(0.033);
                if path.last() != Some(&g.ghosts[0].mover.at) {
                    path.push(g.ghosts[0].mover.at);
                }
            }
            path
        };
        let came = track(&mut g, 1.3);
        assert!(came.len() >= 5 && g.caught.is_none());
        // As a power pellet does.
        g.ghosts[0].mover.turn_back();
        (g.ghosts[0].scared, g.power) = (true, POWER);
        let went = track(&mut g, 1.3);
        let back: Vec<_> = came.iter().rev().skip(1).take(3).collect();
        assert_eq!(went.iter().take(3).collect::<Vec<_>>(), back, "came {came:?}, went {went:?}");
    }

    #[test]
    fn each_ghost_hunts_its_own_way() {
        let g = game(6, 1);
        assert_eq!(g.ghosts.iter().map(|gh| gh.hunt).collect::<Vec<_>>(), Hunt::ALL);
        // Ambushers aim ahead of the player, the way they face.
        let mut g = game(1, 1);
        let (x, y) = g.start;
        g.player = Mover::standing(g.start, Dir::Left);
        let ahead = g.ahead(4);
        assert!(ahead.1 == y && matches!(x - ahead.0, 3 | 4), "{ahead:?} from {:?}", g.start);
        g.player.dir = Dir::Up;
        assert_eq!(g.ahead(4), g.start, "not through the door");
        // Flankers aim for the far side of the player from another ghost.
        let mut g = game(3, 1);
        let (x, y) = g.player.at;
        ghost_at(&mut g, 0, (x - 2, y), Dir::Right);
        assert_eq!(g.flank_point(2), Some(((x + 2) as f32, y as f32)));
        assert_eq!(g.flank_point(0), None, "not with no one to flank with");
    }

    #[test]
    fn hunting_ghosts_close_in() {
        for hunt in [Hunt::Chaser, Hunt::Ambusher, Hunt::Predictor, Hunt::Flanker] {
            for seed in 1..=5 {
                let mut g = game(1, seed);
                hold_still(&mut g);
                ghost_at(&mut g, 0, (1, 1), Dir::Right);
                g.ghosts[0].hunt = hunt;
                run(&mut g, 15.0);
                assert!(g.lives < LIVES, "{hunt:?} finds a player who stays put");
            }
        }
    }

    #[test]
    fn difficulty_sets_the_ghosts_pace() {
        let paced = |level| MazeChase::seeded(WIDTH, HEIGHT, Settings { level, ghosts: 1, ..Settings::default() }, 1);
        let step = |level| paced(level).ghost_step();
        assert!(step(Level::Easy) > step(Level::Normal) && step(Level::Normal) > PLAYER_STEP, "slower than you");
        assert!(step(Level::Hard) < PLAYER_STEP, "a hard ghost outruns you");
        // Tiles a ghost covers in a second and a bit, far from the player.
        let tiles = |level| {
            let mut g = paced(level);
            hold_still(&mut g);
            ghost_at(&mut g, 0, (1, 1), Dir::Right);
            let (mut at, mut moved) = (g.ghosts[0].mover.at, 0);
            for _ in 0..40 {
                g.update(0.033);
                moved += usize::from(g.ghosts[0].mover.at != at);
                at = g.ghosts[0].mover.at;
            }
            assert_eq!(g.lives, LIVES);
            assert!((g.ghosts[0].mover.step - g.ghost_step()).abs() < 1e-6);
            moved
        };
        let (easy, normal, hard) = (tiles(Level::Easy), tiles(Level::Normal), tiles(Level::Hard));
        assert!(easy < normal && normal < hard, "{easy} < {normal} < {hard} tiles");
    }

    #[test]
    fn scared_ghosts_slow_down() {
        let mut g = MazeChase::seeded(WIDTH, HEIGHT, Settings { level: Level::Hard, ..Settings::default() }, 1);
        hold_still(&mut g);
        ghost_at(&mut g, 0, (1, 1), Dir::Right);
        (g.ghosts[0].scared, g.power) = (true, POWER);
        g.update(0.05);
        assert!((g.ghosts[0].mover.step - g.ghost_step() * SCARED_SLOWER).abs() < 1e-6);
    }

    #[test]
    fn clearing_the_maze_deals_the_next_round() {
        let mut g = game(1, 1);
        g.ghosts.clear();
        for row in g.pellets.iter_mut() {
            row.fill(None);
        }
        let (x, y) = g.start;
        g.pellets[y][x - 1] = Some(Pellet::Small);
        (g.left, g.total) = (1, 1);
        let (walls, score) = (g.walls.clone(), g.score);
        g.handle_key(KeyCode::Left);
        run(&mut g, PLAYER_STEP + 0.05);
        assert!(g.cleared.is_some() && g.left == 0);
        g.handle_key(KeyCode::Char(' '));
        assert!(!g.paused, "nothing to pause between rounds");
        run(&mut g, CLEARED);
        assert_eq!((g.round, g.cleared, g.lives), (2, None, LIVES));
        assert_eq!(g.score, score + PELLET_POINTS, "the score carries on");
        assert_ne!(g.walls, walls, "a new maze");
        assert!(g.ready() && g.left == g.total && g.total > 0);
        assert_eq!(g.ghosts.len(), 1, "the ghosts come back");
    }

    #[test]
    fn pause_freezes_and_restart_keeps_the_settings() {
        let chosen = Settings { maze: Complexity::Twisty, level: Level::Easy, ghosts: 6, percent: 50 };
        let mut g = MazeChase::seeded(WIDTH, HEIGHT, chosen, 1);
        g.handle_key(KeyCode::Left);
        run(&mut g, 0.5);
        g.handle_key(KeyCode::Char(' '));
        let player = g.player;
        run(&mut g, 1.0);
        assert_eq!(g.player, player);
        g.handle_key(KeyCode::Char('r'));
        assert_eq!((g.settings, g.ghosts.len(), g.round), (chosen, 6, 1));
        assert!(!g.paused && g.ready() && g.score == 0);
    }
}
