//! Shikaku: divide the grid into rectangles so that each rectangle holds
//! exactly one number, and that number is its area. Every puzzle has exactly
//! one solution.

use std::time::{SystemTime, UNIX_EPOCH};

use crossterm::event::KeyCode;

/// A rectangle of cells, corners inclusive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region {
    pub top: usize,
    pub left: usize,
    pub bottom: usize,
    pub right: usize,
}

impl Region {
    /// The rectangle with `a` and `b` at opposite corners.
    pub fn spanning(a: (usize, usize), b: (usize, usize)) -> Self {
        Self { top: a.0.min(b.0), left: a.1.min(b.1), bottom: a.0.max(b.0), right: a.1.max(b.1) }
    }

    pub fn area(&self) -> usize {
        (self.bottom - self.top + 1) * (self.right - self.left + 1)
    }

    pub fn contains(&self, (r, c): (usize, usize)) -> bool {
        (self.top..=self.bottom).contains(&r) && (self.left..=self.right).contains(&c)
    }

    fn overlaps(&self, o: &Region) -> bool {
        self.top <= o.bottom && o.top <= self.bottom && self.left <= o.right && o.left <= self.right
    }

    fn cells(self) -> impl Iterator<Item = (usize, usize)> {
        (self.top..=self.bottom).flat_map(move |r| (self.left..=self.right).map(move |c| (r, c)))
    }
}

pub struct Shikaku {
    pub rows: usize,
    pub cols: usize,
    /// The number in each cell, if it has one.
    pub clues: Vec<Vec<Option<usize>>>,
    /// The rectangles you have drawn. They never overlap.
    pub regions: Vec<Region>,
    pub cursor: (usize, usize),
    /// The corner of the rectangle being drawn; the cursor is the other corner.
    pub anchor: Option<(usize, usize)>,
    pub won: bool,
    seed: u64,
}

/// The classic 7×7 puzzle.
impl Default for Shikaku {
    fn default() -> Self {
        Self::new(7, 7)
    }
}

impl Shikaku {
    /// A new random `rows`×`cols` puzzle.
    pub fn new(rows: usize, cols: usize) -> Self {
        let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
        Self::seeded(rows, cols, seed)
    }

    /// The puzzle `seed` makes.
    pub fn seeded(rows: usize, cols: usize, seed: u64) -> Self {
        let mut game = Self {
            rows,
            cols,
            clues: vec![vec![None; cols]; rows],
            regions: Vec::new(),
            cursor: (0, 0),
            anchor: None,
            won: false,
            seed: seed | 1,
        };
        game.generate();
        game
    }

    /// A fresh puzzle of the same size.
    pub fn reset(&mut self) {
        *self = Self::new(self.rows, self.cols);
    }

    /// Arrows (or WASD/HJKL) move the cursor. Enter or space starts a
    /// rectangle at the cursor and, pressed again, places it from there to the
    /// cursor, replacing any rectangles it overlaps. Backspace, Delete or X
    /// cancels the one being drawn, or removes the one under the cursor.
    pub fn handle_key(&mut self, key: KeyCode) {
        if key == KeyCode::Char('r') {
            return self.reset();
        }
        if self.won {
            return;
        }
        let (r, c) = self.cursor;
        match key {
            KeyCode::Up | KeyCode::Char('w' | 'k') => self.cursor.0 = r.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('s' | 'j') => self.cursor.0 = (r + 1).min(self.rows - 1),
            KeyCode::Left | KeyCode::Char('a' | 'h') => self.cursor.1 = c.saturating_sub(1),
            KeyCode::Right | KeyCode::Char('d' | 'l') => self.cursor.1 = (c + 1).min(self.cols - 1),
            KeyCode::Enter | KeyCode::Char(' ') => match self.anchor.take() {
                None => self.anchor = Some(self.cursor),
                Some(a) => self.place(Region::spanning(a, self.cursor)),
            },
            KeyCode::Backspace | KeyCode::Delete | KeyCode::Char('x') => {
                if self.anchor.take().is_none() {
                    self.regions.retain(|g| !g.contains(self.cursor));
                }
            }
            _ => {}
        }
    }

    /// The rectangle being drawn, from the anchor to the cursor.
    pub fn pending(&self) -> Option<Region> {
        self.anchor.map(|a| Region::spanning(a, self.cursor))
    }

    /// The drawn rectangle covering a cell, if any.
    pub fn region_at(&self, cell: (usize, usize)) -> Option<Region> {
        self.regions.iter().copied().find(|g| g.contains(cell))
    }

    /// Whether a rectangle holds exactly one number, equal to its area.
    pub fn satisfied(&self, g: Region) -> bool {
        let mut numbers = g.cells().filter_map(|(r, c)| self.clues[r][c]);
        numbers.next() == Some(g.area()) && numbers.next().is_none()
    }

    pub fn place(&mut self, g: Region) {
        if self.won || g.bottom >= self.rows || g.right >= self.cols {
            return;
        }
        self.regions.retain(|o| !o.overlaps(&g));
        self.regions.push(g);
        // Rectangles never overlap, so covering every cell means their areas
        // add up to the whole grid.
        self.won = self.regions.iter().map(Region::area).sum::<usize>() == self.rows * self.cols
            && self.regions.iter().all(|&g| self.satisfied(g));
    }

    /// Cut the grid into random rectangles of two cells or more and put each
    /// one's area in one of its cells. While another division also fits the
    /// numbers, move the number in each rectangle that division doesn't use;
    /// if that gets stuck, cut the grid again. Rarely, after many tries, it
    /// settles for a puzzle with more than one solution.
    fn generate(&mut self) {
        let max_area = (self.rows * self.cols / 6).clamp(4, 12);
        let mut fallback = None;
        for _ in 0..100 {
            let Some(parts) = self.partition(max_area) else { continue };
            let mut spots: Vec<usize> = parts.iter().map(|g| self.random() % g.area()).collect();
            for _ in 0..20 {
                let clues: Vec<(usize, usize, usize)> = parts
                    .iter()
                    .zip(&spots)
                    .map(|(g, k)| {
                        let w = g.right - g.left + 1;
                        (g.top + k / w, g.left + k % w, g.area())
                    })
                    .collect();
                let found = solutions(self.rows, self.cols, &clues, 2);
                if found.len() == 1 {
                    return self.set_clues(&clues);
                }
                fallback.get_or_insert(clues);
                for (g, spot) in parts.iter().zip(&mut spots) {
                    if !found.iter().all(|s| s.contains(g)) {
                        *spot = self.random() % g.area();
                    }
                }
            }
        }
        if let Some(clues) = fallback {
            self.set_clues(&clues);
        }
    }

    fn set_clues(&mut self, clues: &[(usize, usize, usize)]) {
        for &(r, c, n) in clues {
            self.clues[r][c] = Some(n);
        }
    }

    /// Cover the grid with random rectangles, each placed with its top-left
    /// corner on the first uncovered cell in reading order. `None` if a cell
    /// is left that only a single-cell rectangle would fit.
    fn partition(&mut self, max_area: usize) -> Option<Vec<Region>> {
        let (rows, cols) = (self.rows, self.cols);
        let mut covered = vec![vec![false; cols]; rows];
        let mut parts = Vec::new();
        while let Some((r, c)) = (0..rows * cols).map(|i| (i / cols, i % cols)).find(|&(r, c)| !covered[r][c]) {
            let mut shapes = Vec::new();
            for h in 1..=rows - r {
                for w in 1..=cols - c {
                    let g = Region { top: r, left: c, bottom: r + h - 1, right: c + w - 1 };
                    if (2..=max_area).contains(&g.area()) && g.cells().all(|(y, x)| !covered[y][x]) {
                        shapes.push(g);
                    }
                }
            }
            if shapes.is_empty() {
                return None;
            }
            let g = shapes[self.random() % shapes.len()];
            for (y, x) in g.cells() {
                covered[y][x] = true;
            }
            parts.push(g);
        }
        Some(parts)
    }

    fn random(&mut self) -> usize {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed as usize
    }
}

/// Up to `limit` ways to divide a `rows`×`cols` grid for these numbers, given
/// as (row, column, number). Every number needs one rectangle and every cell
/// needs exactly one, so the search always settles whichever number or cell
/// has the fewest rectangles left, and backs out as soon as either has none.
fn solutions(rows: usize, cols: usize, clues: &[(usize, usize, usize)], limit: usize) -> Vec<Vec<Region>> {
    // Every rectangle of the right area that holds its number and no other.
    let options: Vec<Vec<Region>> = clues
        .iter()
        .map(|&(r, c, n)| {
            let mut out = Vec::new();
            for h in (1..=n).filter(|h| n % h == 0 && *h <= rows) {
                let w = n / h;
                for top in r.saturating_sub(h - 1)..=r.min(rows - h) {
                    for left in c.saturating_sub(w - 1)..=c.min(cols.saturating_sub(w)) {
                        let g = Region { top, left, bottom: top + h - 1, right: left + w - 1 };
                        if g.right < cols && clues.iter().all(|&(y, x, _)| (y, x) == (r, c) || !g.contains((y, x))) {
                            out.push(g);
                        }
                    }
                }
            }
            out
        })
        .collect();
    let mut found = Vec::new();
    let mut chosen = vec![None; clues.len()];
    let mut covered = vec![vec![false; cols]; rows];
    search(&options, &mut chosen, &mut covered, limit, &mut found);
    found
}

fn search(
    options: &[Vec<Region>],
    chosen: &mut [Option<Region>],
    covered: &mut [Vec<bool>],
    limit: usize,
    found: &mut Vec<Vec<Region>>,
) {
    let (rows, cols) = (covered.len(), covered[0].len());
    // The rectangles still possible: unused numbers' options on free cells.
    let mut live: Vec<(usize, Region)> = Vec::new();
    let mut fewest: Option<(usize, usize)> = None;
    for i in (0..options.len()).filter(|&i| chosen[i].is_none()) {
        let before = live.len();
        live.extend(options[i].iter().filter(|g| g.cells().all(|(r, c)| !covered[r][c])).map(|&g| (i, g)));
        let n = live.len() - before;
        if n == 0 {
            return;
        }
        if fewest.is_none_or(|(_, m)| n < m) {
            fewest = Some((i, n));
        }
    }
    let Some((clue, clue_options)) = fewest else {
        // Every number has its rectangle; their areas add up to the grid.
        found.push(chosen.iter().flatten().copied().collect());
        return;
    };
    let mut reach = vec![vec![0; cols]; rows];
    for (_, g) in &live {
        for (r, c) in g.cells() {
            reach[r][c] += 1;
        }
    }
    let mut cell: Option<((usize, usize), usize)> = None;
    for (r, c) in (0..rows).flat_map(|r| (0..cols).map(move |c| (r, c))).filter(|&(r, c)| !covered[r][c]) {
        let n = reach[r][c];
        if n == 0 {
            return;
        }
        if cell.is_none_or(|(_, m)| n < m) {
            cell = Some(((r, c), n));
        }
    }
    let branches: Vec<(usize, Region)> = match cell {
        Some((at, n)) if n < clue_options => live.into_iter().filter(|(_, g)| g.contains(at)).collect(),
        _ => live.into_iter().filter(|&(i, _)| i == clue).collect(),
    };
    for (i, g) in branches {
        if found.len() >= limit {
            return;
        }
        for (r, c) in g.cells() {
            covered[r][c] = true;
        }
        chosen[i] = Some(g);
        search(options, chosen, covered, limit, found);
        chosen[i] = None;
        for (r, c) in g.cells() {
            covered[r][c] = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clue_list(g: &Shikaku) -> Vec<(usize, usize, usize)> {
        let mut out = Vec::new();
        for (r, row) in g.clues.iter().enumerate() {
            for (c, n) in row.iter().enumerate() {
                if let Some(n) = n {
                    out.push((r, c, *n));
                }
            }
        }
        out
    }

    #[test]
    fn puzzles_have_exactly_one_solution() {
        for (rows, cols) in [(5, 5), (7, 7), (10, 10), (8, 12)] {
            for seed in [1, 2, 3, 42, 12_345] {
                let g = Shikaku::seeded(rows, cols, seed);
                let clues = clue_list(&g);
                assert_eq!(clues.iter().map(|c| c.2).sum::<usize>(), rows * cols, "{rows}x{cols} seed {seed}");
                assert!(clues.iter().all(|c| c.2 >= 2), "no single-cell rectangles");
                assert_eq!(solutions(rows, cols, &clues, 2).len(), 1, "{rows}x{cols} seed {seed}");
            }
        }
    }

    #[test]
    fn placing_the_solution_wins() {
        let mut g = Shikaku::seeded(7, 7, 9);
        let answer = solutions(7, 7, &clue_list(&g), 1).remove(0);
        let (last, rest) = answer.split_last().unwrap();
        for &region in rest {
            g.place(region);
        }
        assert!(!g.won);
        // Draw the last one with the keys: corner, move, corner.
        g.cursor = (last.top, last.left);
        g.handle_key(KeyCode::Enter);
        for _ in last.top..last.bottom {
            g.handle_key(KeyCode::Down);
        }
        for _ in last.left..last.right {
            g.handle_key(KeyCode::Right);
        }
        assert_eq!(g.pending(), Some(*last));
        g.handle_key(KeyCode::Enter);
        assert!(g.won);
    }

    #[test]
    fn rectangles_must_match_their_number() {
        let mut g = Shikaku::seeded(5, 5, 4);
        g.clues = vec![vec![None; 5]; 5];
        g.clues[0][0] = Some(4);
        g.clues[0][1] = Some(2);
        assert!(!g.satisfied(Region::spanning((1, 0), (2, 1))), "no number");
        assert!(!g.satisfied(Region::spanning((0, 0), (1, 1))), "two numbers");
        assert!(!g.satisfied(Region::spanning((0, 0), (2, 0))), "wrong area");
        assert!(g.satisfied(Region::spanning((0, 0), (3, 0))));
    }

    #[test]
    fn a_new_rectangle_replaces_the_ones_it_overlaps() {
        let mut g = Shikaku::seeded(5, 5, 4);
        g.place(Region::spanning((0, 0), (1, 1)));
        g.place(Region::spanning((3, 3), (4, 4)));
        g.place(Region::spanning((1, 1), (2, 2)));
        assert_eq!(g.regions.len(), 2);
        assert_eq!(g.region_at((0, 0)), None);
        assert_eq!(g.region_at((2, 2)), Some(Region::spanning((1, 1), (2, 2))));
    }

    #[test]
    fn delete_cancels_or_erases() {
        let mut g = Shikaku::seeded(5, 5, 4);
        g.place(Region::spanning((0, 0), (1, 1)));
        g.handle_key(KeyCode::Enter);
        g.handle_key(KeyCode::Char('x'));
        assert_eq!((g.anchor, g.regions.len()), (None, 1), "first press cancels the drawing");
        g.handle_key(KeyCode::Char('x'));
        assert!(g.regions.is_empty(), "then it erases the rectangle under the cursor");
    }

    #[test]
    fn the_cursor_stays_on_the_grid() {
        let mut g = Shikaku::seeded(5, 7, 4);
        for _ in 0..10 {
            g.handle_key(KeyCode::Up);
            g.handle_key(KeyCode::Left);
        }
        assert_eq!(g.cursor, (0, 0));
        for _ in 0..10 {
            g.handle_key(KeyCode::Down);
            g.handle_key(KeyCode::Right);
        }
        assert_eq!(g.cursor, (4, 6));
    }

    #[test]
    fn restart_deals_a_new_puzzle_of_the_same_size() {
        let mut g = Shikaku::seeded(6, 8, 4);
        g.place(Region::spanning((0, 0), (1, 1)));
        g.handle_key(KeyCode::Char('r'));
        assert_eq!((g.rows, g.cols, g.regions.len()), (6, 8, 0));
    }
}
