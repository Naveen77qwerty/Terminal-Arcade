//! Arrows: the board is covered in arrows, each a line of cells that bends
//! its way across the grid and ends in a head. Pick one and it slides off
//! the board head first, its body following, as long as nothing lies between
//! its head and the edge it points to; picking a blocked one costs a life.
//! Clear the board to win. Every board can be cleared, and since arrows only
//! ever leave, the order you clear them in never matters.

use std::time::{SystemTime, UNIX_EPOCH};

use crossterm::event::KeyCode;

/// Lives at the start of each board.
pub const LIVES: u8 = 3;
/// How many colours arrows are drawn in: enough that touching arrows never
/// need to share one.
pub const COLORS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    pub const ALL: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

    /// The change in row and column for one step this way.
    pub fn step(self) -> (isize, isize) {
        match self {
            Dir::Up => (-1, 0),
            Dir::Down => (1, 0),
            Dir::Left => (0, -1),
            Dir::Right => (0, 1),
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

    /// The way from cell `a` to the cell `b` next to it.
    pub fn between(a: (isize, isize), b: (isize, isize)) -> Dir {
        match (b.0 - a.0, b.1 - a.1) {
            (-1, 0) => Dir::Up,
            (1, 0) => Dir::Down,
            (0, -1) => Dir::Left,
            _ => Dir::Right,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arrow {
    /// Its cells from tail to head, each next to the one before. There are
    /// always at least two.
    pub cells: Vec<(usize, usize)>,
    /// Whether it has left the board.
    pub out: bool,
    /// Which of `COLORS` colours it is drawn in. Arrows that touch never
    /// share one.
    pub color: usize,
}

impl Arrow {
    pub fn head(&self) -> (usize, usize) {
        self.cells[self.cells.len() - 1]
    }

    /// The way the head points: straight on from the cell behind it.
    pub fn dir(&self) -> Dir {
        let at = |(r, c): (usize, usize)| (r as isize, c as isize);
        Dir::between(at(self.cells[self.cells.len() - 2]), at(self.head()))
    }
}

/// What the last pick did, for the screen to show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shot {
    pub arrow: usize,
    /// The arrow in its way, when it could not leave.
    pub blocker: Option<usize>,
}

pub struct Arrows {
    pub rows: usize,
    pub cols: usize,
    pub arrows: Vec<Arrow>,
    /// The arrow on each cell. Arrows that have left are on no cell, and a
    /// few cells may hold no arrow from the start.
    pub board: Vec<Vec<Option<usize>>>,
    pub cursor: (usize, usize),
    pub lives: u8,
    pub won: bool,
    pub shot: Option<Shot>,
    /// Picks so far, so the screen can tell when there is a new one.
    pub shots: u32,
    seed: u64,
}

impl Default for Arrows {
    fn default() -> Self {
        Self::new(8, 8)
    }
}

impl Arrows {
    /// A new random `rows`×`cols` board.
    pub fn new(rows: usize, cols: usize) -> Self {
        let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
        Self::seeded(rows, cols, seed)
    }

    /// The board `seed` makes.
    pub fn seeded(rows: usize, cols: usize, seed: u64) -> Self {
        let mut game = Self {
            rows,
            cols,
            arrows: Vec::new(),
            board: vec![vec![None; cols]; rows],
            cursor: (0, 0),
            lives: LIVES,
            won: false,
            shot: None,
            shots: 0,
            seed: seed | 1,
        };
        game.generate();
        game.paint();
        game.won = game.arrows.is_empty();
        game
    }

    /// A fresh board of the same size.
    pub fn reset(&mut self) {
        *self = Self::new(self.rows, self.cols);
    }

    pub fn lost(&self) -> bool {
        self.lives == 0
    }

    pub fn left(&self) -> usize {
        self.arrows.iter().filter(|a| !a.out).count()
    }

    /// Arrow keys (or WASD/HJKL) move the cursor; Enter or space fires the
    /// arrow under it.
    pub fn handle_key(&mut self, key: KeyCode) {
        if key == KeyCode::Char('r') {
            return self.reset();
        }
        if self.won || self.lost() {
            return;
        }
        let (r, c) = self.cursor;
        match key {
            KeyCode::Up | KeyCode::Char('w' | 'k') => self.cursor.0 = r.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('s' | 'j') => self.cursor.0 = (r + 1).min(self.rows - 1),
            KeyCode::Left | KeyCode::Char('a' | 'h') => self.cursor.1 = c.saturating_sub(1),
            KeyCode::Right | KeyCode::Char('d' | 'l') => self.cursor.1 = (c + 1).min(self.cols - 1),
            KeyCode::Enter | KeyCode::Char(' ') => self.fire(self.cursor),
            _ => {}
        }
    }

    /// The cells from arrow `i`'s head to the edge it points to, nearest
    /// first, whatever is on them.
    pub fn ray(&self, i: usize) -> Vec<(usize, usize)> {
        let (dr, dc) = self.arrows[i].dir().step();
        let next = |&(r, c): &(usize, usize)| Some((r.checked_add_signed(dr)?, c.checked_add_signed(dc)?));
        std::iter::successors(next(&self.arrows[i].head()), next)
            .take_while(|&(r, c)| r < self.rows && c < self.cols)
            .collect()
    }

    /// The nearest arrow between arrow `i`'s head and the edge, if any.
    pub fn blocker(&self, i: usize) -> Option<usize> {
        self.ray(i).into_iter().find_map(|(r, c)| self.board[r][c])
    }

    /// Send the arrow covering `cell` off the board, or lose a life if
    /// another arrow is in its way. A cell with no arrow does nothing.
    pub fn fire(&mut self, (r, c): (usize, usize)) {
        if self.won || self.lost() {
            return;
        }
        let Some(i) = self.board[r][c] else {
            return;
        };
        let blocker = self.blocker(i);
        self.shots += 1;
        self.shot = Some(Shot { arrow: i, blocker });
        if blocker.is_some() {
            self.lives -= 1;
            return;
        }
        for &(r, c) in &self.arrows[i].cells {
            self.board[r][c] = None;
        }
        self.arrows[i].out = true;
        self.won = self.arrows.iter().all(|a| a.out);
    }

    /// Lay arrows in an order they could leave in: each new head looks to
    /// the edge over only arrows laid before it, which all leave first. Such
    /// heads are the first and last empty cells in each row and column. From
    /// the head the body winds back through empty cells.
    fn generate(&mut self) {
        let longest = self.rows.min(self.cols).clamp(4, 12);
        loop {
            let heads = self.heads();
            if heads.is_empty() {
                break;
            }
            let (head, dir) = heads[self.random() % heads.len()];
            let want = 3 + self.random() % (longest - 2);
            let i = self.arrows.len();
            let mut cells = vec![head];
            self.board[head.0][head.1] = Some(i);
            // The cell behind the head is in line with it; after that the
            // body may turn.
            let mut going = dir.back();
            while cells.len() < want {
                let at = cells[cells.len() - 1];
                let options: Vec<Dir> = if cells.len() == 1 {
                    vec![going]
                } else {
                    Dir::ALL.into_iter().filter(|&d| self.empty_next(at, d).is_some()).collect()
                };
                let Some(d) = self.choose(at, going, &options) else {
                    break;
                };
                let (r, c) = self.empty_next(at, d).expect("chosen from empty cells");
                self.board[r][c] = Some(i);
                cells.push((r, c));
                going = d;
            }
            cells.reverse();
            self.arrows.push(Arrow { cells, out: false, color: 0 });
        }
    }

    /// Colour the arrows so that touching ones differ. Arrows touch as
    /// regions of a map do, so some arrow always touches at most five
    /// others; setting such arrows aside one by one and colouring them in
    /// reverse leaves each at most five coloured neighbours, so six colours
    /// always do.
    fn paint(&mut self) {
        let n = self.arrows.len();
        let mut touching = vec![Vec::new(); n];
        for (i, a) in self.arrows.iter().enumerate() {
            for &cell in &a.cells {
                for d in Dir::ALL {
                    if let Some((r, c)) = self.next(cell, d)
                        && let Some(j) = self.board[r][c]
                        && j != i
                        && !touching[i].contains(&j)
                    {
                        touching[i].push(j);
                    }
                }
            }
        }
        let mut degree: Vec<usize> = touching.iter().map(Vec::len).collect();
        let mut set_aside = vec![false; n];
        let mut order = Vec::with_capacity(n);
        for _ in 0..n {
            let i = (0..n).filter(|&i| !set_aside[i]).min_by_key(|&i| degree[i]).expect("one is left");
            set_aside[i] = true;
            order.push(i);
            for &j in &touching[i] {
                degree[j] = degree[j].saturating_sub(1);
            }
        }
        let mut colored = vec![false; n];
        for &i in order.iter().rev() {
            let taken: Vec<usize> = touching[i].iter().filter(|&&j| colored[j]).map(|&j| self.arrows[j].color).collect();
            // Start from a different colour each time so the board is mixed.
            let start = self.random() % COLORS;
            let k = (0..COLORS).map(|k| (start + k) % COLORS).find(|k| !taken.contains(k)).expect("six colours suffice");
            self.arrows[i].color = k;
            colored[i] = true;
        }
    }

    /// Where a new head can go, and the way it points: a cell that sees the
    /// edge over filled cells only, with an empty cell behind it.
    fn heads(&self) -> Vec<((usize, usize), Dir)> {
        let empty = |&(r, c): &(usize, usize)| self.board[r][c].is_none();
        let mut ends = Vec::new();
        for c in 0..self.cols {
            let mut line = (0..self.rows).map(|r| (r, c)).filter(empty);
            if let Some(first) = line.next() {
                ends.push((first, Dir::Up));
                ends.push((line.next_back().unwrap_or(first), Dir::Down));
            }
        }
        for r in 0..self.rows {
            let mut line = (0..self.cols).map(|c| (r, c)).filter(empty);
            if let Some(first) = line.next() {
                ends.push((first, Dir::Left));
                ends.push((line.next_back().unwrap_or(first), Dir::Right));
            }
        }
        ends.retain(|&(cell, dir)| self.empty_next(cell, dir.back()).is_some());
        ends
    }

    /// The next step of a body. A neighbour that would be left with no empty
    /// cell beside it is taken, so it is not stranded as a hole; otherwise
    /// the body keeps straight a little over half the time.
    fn choose(&mut self, at: (usize, usize), going: Dir, options: &[Dir]) -> Option<Dir> {
        let onward = |d: Dir| {
            let next = self.empty_next(at, d).expect("an empty neighbour");
            Dir::ALL.into_iter().filter(|&e| self.empty_next(next, e).is_some()).count()
        };
        if let Some(&d) = options.iter().find(|&&d| onward(d) == 0) {
            return Some(d);
        }
        if options.contains(&going) && self.random() % 100 < 55 {
            return Some(going);
        }
        (!options.is_empty()).then(|| options[self.random() % options.len()])
    }

    /// The cell one step from `at`, if it is on the board.
    fn next(&self, (r, c): (usize, usize), d: Dir) -> Option<(usize, usize)> {
        let (dr, dc) = d.step();
        let (r, c) = (r.checked_add_signed(dr)?, c.checked_add_signed(dc)?);
        (r < self.rows && c < self.cols).then_some((r, c))
    }

    /// The cell one step from `at`, if it is on the board and empty.
    fn empty_next(&self, at: (usize, usize), d: Dir) -> Option<(usize, usize)> {
        self.next(at, d).filter(|&(r, c)| self.board[r][c].is_none())
    }

    fn random(&mut self) -> usize {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A board holding just these arrows, each given tail to head.
    fn board(rows: usize, cols: usize, arrows: &[&[(usize, usize)]]) -> Arrows {
        let mut g = Arrows::seeded(rows, cols, 1);
        g.board = vec![vec![None; cols]; rows];
        g.arrows = arrows.iter().map(|cells| Arrow { cells: cells.to_vec(), out: false, color: 0 }).collect();
        for (i, a) in g.arrows.iter().enumerate() {
            for &(r, c) in &a.cells {
                g.board[r][c] = Some(i);
            }
        }
        g.won = false;
        g
    }

    fn free_arrow(g: &Arrows) -> Option<usize> {
        (0..g.arrows.len()).find(|&i| !g.arrows[i].out && g.blocker(i).is_none())
    }

    const SIZES: [(usize, usize); 7] = [(2, 2), (3, 5), (6, 6), (8, 8), (12, 16), (20, 25), (40, 60)];
    const SEEDS: [u64; 5] = [1, 2, 3, 42, 12_345];

    #[test]
    fn arrows_are_unbroken_lines_that_cover_the_board() {
        for (rows, cols) in SIZES {
            for seed in SEEDS {
                let g = Arrows::seeded(rows, cols, seed);
                let mut covered = 0;
                for (i, a) in g.arrows.iter().enumerate() {
                    assert!(a.cells.len() >= 2, "{rows}x{cols} seed {seed}: arrow {i} is a single cell");
                    for pair in a.cells.windows(2) {
                        let ((r1, c1), (r2, c2)) = (pair[0], pair[1]);
                        assert_eq!(r1.abs_diff(r2) + c1.abs_diff(c2), 1, "arrow {i} is broken");
                    }
                    for &(r, c) in &a.cells {
                        assert_eq!(g.board[r][c], Some(i), "arrow {i} overlaps another");
                        covered += 1;
                    }
                }
                let cells = rows * cols;
                if cells >= 36 {
                    assert!(covered * 100 >= cells * 90, "{rows}x{cols} seed {seed}: {covered}/{cells} covered");
                }
            }
        }
    }

    #[test]
    fn touching_arrows_differ_in_colour() {
        for (rows, cols) in SIZES {
            for seed in SEEDS {
                let g = Arrows::seeded(rows, cols, seed);
                for r in 0..rows {
                    for c in 0..cols {
                        let Some(a) = g.board[r][c] else { continue };
                        for (r2, c2) in [(r + 1, c), (r, c + 1)].into_iter().filter(|&(r2, c2)| r2 < rows && c2 < cols) {
                            if let Some(b) = g.board[r2][c2] {
                                let (ca, cb) = (g.arrows[a].color, g.arrows[b].color);
                                assert!(a == b || ca != cb, "{rows}x{cols} seed {seed}: {a} and {b} share colour {ca}");
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn boards_can_be_cleared() {
        for (rows, cols) in SIZES {
            for seed in SEEDS {
                let mut g = Arrows::seeded(rows, cols, seed);
                while let Some(i) = free_arrow(&g) {
                    g.cursor = g.arrows[i].cells[0];
                    g.handle_key(KeyCode::Enter);
                }
                assert!(g.won, "{rows}x{cols} seed {seed}: cleared");
                assert_eq!(g.lives, LIVES);
            }
        }
    }

    #[test]
    fn arrows_vary_in_length_and_bend() {
        let g = Arrows::seeded(12, 16, 7);
        let lengths: std::collections::BTreeSet<usize> = g.arrows.iter().map(|a| a.cells.len()).collect();
        assert!(lengths.len() >= 4, "lengths {lengths:?}");
        let bends = |a: &Arrow| a.cells.windows(3).filter(|w| w[0].0 != w[2].0 && w[0].1 != w[2].1).count();
        assert!(g.arrows.iter().filter(|a| bends(a) >= 2).count() >= 3, "several arrows bend more than once");
    }

    #[test]
    fn an_arrow_needs_a_clear_path_ahead_of_its_head() {
        // An L pointing right along the top row, and one pointing up into it.
        //   ╺━━►.
        //   .▲...
        //   .┃...
        let mut g = board(3, 5, &[&[(0, 0), (0, 1), (0, 2), (0, 3)], &[(2, 1), (1, 1)]]);
        assert_eq!((g.arrows[0].dir(), g.arrows[1].dir()), (Dir::Right, Dir::Up));
        assert_eq!(g.ray(0), [(0, 4)]);
        assert_eq!(g.blocker(0), None);
        assert_eq!(g.blocker(1), Some(0));

        g.fire((2, 1));
        assert_eq!(g.shot, Some(Shot { arrow: 1, blocker: Some(0) }));
        assert_eq!((g.lives, g.arrows[1].out), (LIVES - 1, false), "blocked: stays, costs a life");
        g.fire((1, 2));
        assert_eq!((g.shots, g.lives), (1, LIVES - 1), "an empty cell does nothing");
        // Any cell of an arrow picks the whole arrow.
        g.fire((0, 1));
        assert!(g.arrows[0].out && g.board[0].iter().all(Option::is_none));
        assert!(!g.won);
        g.fire((1, 1));
        assert!(g.won);
    }

    #[test]
    fn the_last_life_ends_the_game() {
        let mut g = board(2, 3, &[&[(0, 0), (0, 1)], &[(1, 2), (0, 2)]]);
        for _ in 0..LIVES {
            g.fire((0, 0));
        }
        assert!(g.lost());
        g.fire((1, 2));
        assert!(!g.arrows[1].out, "nothing moves once lost");
        g.handle_key(KeyCode::Char('r'));
        assert_eq!((g.lives, g.won, g.shot), (LIVES, false, None));
    }

    #[test]
    fn the_cursor_stays_on_the_grid() {
        let mut g = Arrows::seeded(5, 7, 4);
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
    fn restart_deals_a_new_board_of_the_same_size() {
        let mut g = Arrows::seeded(6, 9, 4);
        let i = free_arrow(&g).unwrap();
        g.fire(g.arrows[i].head());
        g.handle_key(KeyCode::Char('r'));
        assert_eq!((g.rows, g.cols, g.shots), (6, 9, 0));
        assert!(g.arrows.iter().all(|a| !a.out));
    }
}
