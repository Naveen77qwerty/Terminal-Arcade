//! Sand Tetris: each piece crumbles into sand when it lands, and the sand runs
//! downhill. Sand of one colour that joins the left wall to the right wall
//! flashes and clears.

use std::time::{SystemTime, UNIX_EPOCH};

use crossterm::event::KeyCode;

use super::tetris::SHAPES;

/// Grains along each side of a block.
pub const GRAIN: i32 = 3;
pub const COLORS: u8 = 4;
/// Ten blocks wide, and as tall as fits an 80×24 terminal.
const WIDTH: usize = 30;
pub const HEIGHT: usize = 40;
/// Seconds per sand step and per grain the piece falls.
pub const SAND_STEP: f32 = 0.025;
const FALL_STEP: f32 = 0.07;
/// Sand steps a clear flashes for before it goes.
const FLASH_STEPS: u32 = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grain {
    pub color: u8,
    /// Which of a few tones of its colour the grain has, for texture.
    pub shade: u8,
}

pub struct SandTetris {
    pub width: usize,
    pub height: usize,
    pub sand: Vec<Vec<Option<Grain>>>,
    pub piece: usize,
    pub color: u8,
    pub rotation: usize,
    /// The grain at the top-left of the piece's 4×4-block box.
    pub x: i32,
    pub y: i32,
    pub score: u32,
    pub over: bool,
    /// Grains being cleared, and the sand steps left until they go.
    pub clearing: Vec<(usize, usize)>,
    pub flash: u32,
    sand_clock: f32,
    fall_clock: f32,
    seed: u64,
}

impl Default for SandTetris {
    fn default() -> Self {
        Self::new(WIDTH, HEIGHT)
    }
}

impl SandTetris {
    pub fn new(width: usize, height: usize) -> Self {
        let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
        Self::seeded(width, height, seed)
    }

    /// A game whose pieces come in an order set by `seed`.
    pub fn seeded(width: usize, height: usize, seed: u64) -> Self {
        let mut game = Self {
            width,
            height,
            sand: vec![vec![None; width]; height],
            piece: 0,
            color: 0,
            rotation: 0,
            x: 0,
            y: 0,
            score: 0,
            over: false,
            clearing: Vec::new(),
            flash: 0,
            sand_clock: 0.0,
            fall_clock: 0.0,
            seed: seed | 1,
        };
        game.spawn();
        game
    }

    pub fn reset(&mut self) {
        *self = Self::new(self.width, self.height);
    }

    pub fn handle_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('r') => self.reset(),
            KeyCode::Left => self.shift(-GRAIN),
            KeyCode::Right => self.shift(GRAIN),
            KeyCode::Up | KeyCode::Char(' ') => self.rotate(),
            // Down one block, or until it lands.
            KeyCode::Down => {
                for _ in 0..GRAIN {
                    if !self.fall() {
                        break;
                    }
                }
            }
            _ => {}
        }
    }

    /// Advance by `dt` seconds: the sand moves and the piece falls.
    pub fn update(&mut self, dt: f32) {
        if self.over {
            return;
        }
        self.sand_clock += dt;
        while self.sand_clock >= SAND_STEP {
            self.sand_clock -= SAND_STEP;
            self.step_sand();
        }
        self.fall_clock += dt;
        while self.fall_clock >= FALL_STEP {
            self.fall_clock -= FALL_STEP;
            self.fall();
        }
    }

    /// Spawn a random piece in a random colour at the top, centred on the
    /// block columns. The game is over if it has no room.
    fn spawn(&mut self) {
        self.piece = self.random() % SHAPES.len();
        self.color = (self.random() % COLORS as usize) as u8;
        self.rotation = 0;
        let top = SHAPES[self.piece].iter().map(|&(_, b)| b).min().unwrap_or(0);
        self.x = (self.width as i32 / GRAIN - 4).max(0) / 2 * GRAIN;
        self.y = -top * GRAIN;
        self.over = !self.fits(self.x, self.y, 0);
    }

    /// Every grain of the falling piece: its position and the grain it is.
    pub fn piece_grains(&self) -> Vec<(i32, i32, Grain)> {
        self.grains_at(self.x, self.y, self.rotation)
    }

    fn grains_at(&self, x: i32, y: i32, rotation: usize) -> Vec<(i32, i32, Grain)> {
        let color = self.color;
        SHAPES[self.piece]
            .iter()
            .flat_map(|&(mut a, mut b)| {
                for _ in 0..rotation {
                    (a, b) = (3 - b, a);
                }
                (0..GRAIN * GRAIN).map(move |i| {
                    let (gx, gy) = (a * GRAIN + i % GRAIN, b * GRAIN + i / GRAIN);
                    (x + gx, y + gy, Grain { color, shade: texture(gx, gy) })
                })
            })
            .collect()
    }

    fn fits(&self, x: i32, y: i32, rotation: usize) -> bool {
        self.grains_at(x, y, rotation).iter().all(|&(gx, gy, _)| {
            (0..self.width as i32).contains(&gx)
                && (0..self.height as i32).contains(&gy)
                && self.sand[gy as usize][gx as usize].is_none()
        })
    }

    fn shift(&mut self, dx: i32) {
        if !self.over && self.fits(self.x + dx, self.y, self.rotation) {
            self.x += dx;
        }
    }

    /// Rotate, nudging a block away from a wall or heap if that makes room.
    fn rotate(&mut self) {
        let r = (self.rotation + 1) % 4;
        if self.over {
            return;
        }
        if let Some(dx) = [0, -GRAIN, GRAIN].into_iter().find(|&dx| self.fits(self.x + dx, self.y, r)) {
            self.x += dx;
            self.rotation = r;
        }
    }

    /// Move the piece down a grain, or land it as sand and spawn the next.
    /// Returns whether it moved.
    fn fall(&mut self) -> bool {
        if self.over {
            return false;
        }
        if self.fits(self.x, self.y + 1, self.rotation) {
            self.y += 1;
            return true;
        }
        for (x, y, grain) in self.piece_grains() {
            if let Some(cell) = self.sand.get_mut(y as usize).and_then(|row| row.get_mut(x as usize))
                && cell.is_none()
            {
                *cell = Some(grain);
            }
        }
        self.spawn();
        false
    }

    /// One step of sand: finish a clear that is flashing, or let every grain
    /// fall or slide one cell and look for a new clear.
    pub fn step_sand(&mut self) {
        if self.flash > 0 {
            self.flash -= 1;
            if self.flash == 0 {
                for &(x, y) in &self.clearing {
                    self.sand[y][x] = None;
                }
                self.score += self.clearing.len() as u32;
                self.clearing.clear();
            }
            return;
        }
        self.settle();
        self.clearing = self.spanning();
        if !self.clearing.is_empty() {
            self.flash = FLASH_STEPS;
        }
    }

    /// Each grain falls into an empty cell below it, or else slides to an
    /// empty cell diagonally below if the cell beside it is empty too. Rows
    /// are swept from the bottom so a grain moves at most once a step.
    fn settle(&mut self) {
        let w = self.width;
        for y in (0..self.height.saturating_sub(1)).rev() {
            // Alternate the sweep direction so heaps don't lean one way.
            let leftward = self.random().is_multiple_of(2);
            for i in 0..w {
                let x = if leftward { w - 1 - i } else { i };
                let Some(grain) = self.sand[y][x] else { continue };
                let to = if self.sand[y + 1][x].is_none() {
                    Some(x)
                } else {
                    let sides = if self.random().is_multiple_of(2) { [-1, 1] } else { [1, -1] };
                    sides.into_iter().map(|d| x as i32 + d).find_map(|nx| {
                        let nx = usize::try_from(nx).ok().filter(|&nx| nx < w)?;
                        (self.sand[y][nx].is_none() && self.sand[y + 1][nx].is_none()).then_some(nx)
                    })
                };
                if let Some(nx) = to {
                    self.sand[y][x] = None;
                    self.sand[y + 1][nx] = Some(grain);
                }
            }
        }
    }

    /// Every grain in a same-coloured patch (touching sides or corners) that
    /// reaches from the left wall to the right wall.
    fn spanning(&self) -> Vec<(usize, usize)> {
        let (w, h) = (self.width, self.height);
        let mut seen = vec![vec![false; w]; h];
        let mut out = Vec::new();
        for y0 in 0..h {
            let Some(start) = self.sand[y0][0] else { continue };
            if seen[y0][0] {
                continue;
            }
            seen[y0][0] = true;
            let (mut stack, mut patch, mut reaches) = (vec![(0, y0)], Vec::new(), false);
            while let Some((x, y)) = stack.pop() {
                patch.push((x, y));
                reaches |= x == w - 1;
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                    let (Some(nx), Some(ny)) = (x.checked_add_signed(dx), y.checked_add_signed(dy)) else {
                        continue;
                    };
                    if nx < w && ny < h && !seen[ny][nx] && self.sand[ny][nx].is_some_and(|g| g.color == start.color) {
                        seen[ny][nx] = true;
                        stack.push((nx, ny));
                    }
                }
            }
            if reaches {
                out.extend(patch);
            }
        }
        out
    }

    fn random(&mut self) -> usize {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed as usize
    }
}

/// A fixed speckle of tones across a piece, so its grains look like sand.
fn texture(x: i32, y: i32) -> u8 {
    let h = (x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663)) as u32;
    (h.wrapping_mul(2_654_435_761) >> 29) as u8 % 4
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grain(color: u8) -> Option<Grain> {
        Some(Grain { color, shade: 0 })
    }

    fn grains(g: &SandTetris) -> usize {
        g.sand.iter().flatten().filter(|c| c.is_some()).count()
    }

    #[test]
    fn a_landed_piece_turns_to_sand_of_its_colour() {
        let mut g = SandTetris::seeded(30, 40, 7);
        let color = g.color;
        while g.fall() {}
        assert_eq!(grains(&g), 4 * (GRAIN * GRAIN) as usize);
        assert!(g.sand.iter().flatten().flatten().all(|s| s.color == color));
        assert!(g.sand[39].iter().any(|c| c.is_some()), "it lands on the floor");
    }

    #[test]
    fn sand_runs_downhill() {
        let mut g = SandTetris::seeded(9, 12, 3);
        // A one-grain-wide column of sand slumps into a heap.
        for row in &mut g.sand {
            row[4] = grain(0);
        }
        for _ in 0..40 {
            g.settle();
        }
        assert_eq!(grains(&g), 12, "no grain is lost");
        let height = |x: usize| (0..12).filter(|&y| g.sand[y][x].is_some()).count();
        assert!(height(4) < 12 && height(3) > 0 && height(5) > 0);
        // Grains rest on something.
        for y in 0..11 {
            for x in 0..9 {
                if g.sand[y][x].is_some() {
                    assert!(g.sand[y + 1][x].is_some(), "grain floating at {x},{y}");
                }
            }
        }
    }

    #[test]
    fn a_colour_reaching_both_walls_clears() {
        let mut g = SandTetris::seeded(10, 12, 5);
        // A band of colour 1 that steps up diagonally, on a floor striped in
        // colours 2 and 3 so the floor itself never joins up.
        let stripe = |x: usize| grain(2 + (x % 2) as u8);
        for x in 0..10 {
            g.sand[11][x] = stripe(x);
            g.sand[if x < 5 { 10 } else { 9 }][x] = grain(1);
        }
        for x in 5..10 {
            g.sand[10][x] = stripe(x);
        }
        g.step_sand();
        assert_eq!(g.clearing.len(), 10);
        assert!(g.clearing.iter().all(|&(x, y)| g.sand[y][x] == grain(1)));
        for _ in 0..FLASH_STEPS {
            g.step_sand();
        }
        assert_eq!(g.score, 10);
        assert!(g.sand.iter().flatten().flatten().all(|s| s.color != 1));
    }

    #[test]
    fn a_band_with_a_gap_or_another_colour_stays() {
        let mut g = SandTetris::seeded(10, 12, 5);
        for x in 0..10 {
            g.sand[11][x] = grain(if x == 5 { 3 } else { 1 });
        }
        g.step_sand();
        assert!(g.clearing.is_empty());
    }

    #[test]
    fn the_game_ends_when_a_piece_has_no_room() {
        let mut g = SandTetris::seeded(30, 40, 9);
        // Fill all but the top four rows in upright stripes, so nothing clears.
        for row in g.sand.iter_mut().skip(4) {
            for (x, c) in row.iter_mut().enumerate() {
                *c = grain((x % 4) as u8);
            }
        }
        for _ in 0..200 {
            g.update(FALL_STEP);
        }
        assert!(g.over);
    }

    #[test]
    fn pieces_stay_in_the_well_and_rotate_off_the_wall() {
        let mut g = SandTetris::seeded(30, 40, 11);
        for _ in 0..20 {
            g.handle_key(KeyCode::Left);
            g.handle_key(KeyCode::Up);
        }
        assert!(g.piece_grains().iter().all(|&(x, _, _)| (0..30).contains(&x)));
        assert_eq!(g.x % GRAIN, 0, "pieces move a block at a time");
    }

    #[test]
    fn reset_keeps_the_well_size() {
        let mut g = SandTetris::seeded(18, 24, 1);
        g.score = 50;
        g.reset();
        assert_eq!((g.width, g.height, g.score), (18, 24, 0));
    }
}
