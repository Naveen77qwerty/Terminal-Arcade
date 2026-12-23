use crossterm::event::KeyCode;

/// The classic well size.
const WIDTH: usize = 10;
const HEIGHT: usize = 20;
pub const SHAPES: [[(i32, i32); 4]; 7] = [
    [(0, 1), (1, 1), (2, 1), (3, 1)],
    [(1, 0), (2, 0), (1, 1), (2, 1)],
    [(1, 0), (0, 1), (1, 1), (2, 1)],
    [(1, 0), (2, 0), (0, 1), (1, 1)],
    [(0, 0), (1, 0), (1, 1), (2, 1)],
    [(0, 0), (0, 1), (1, 1), (2, 1)],
    [(2, 0), (0, 1), (1, 1), (2, 1)],
];
pub struct Tetris {
    pub width: usize,
    pub height: usize,
    pub board: Vec<Vec<bool>>,
    pub piece: usize,
    pub x: i32,
    pub y: i32,
    pub rotation: usize,
    pub over: bool,
    pub score: u32,
}
impl Default for Tetris {
    fn default() -> Self {
        Self::new(WIDTH, HEIGHT)
    }
}
impl Tetris {
    /// A new game in a `width`×`height` well.
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            board: vec![vec![false; width]; height],
            piece: 0,
            x: Self::spawn_x(width),
            y: 0,
            rotation: 0,
            over: false,
            score: 0,
        }
    }
    pub fn reset(&mut self) {
        *self = Self::new(self.width, self.height);
    }
    /// Pieces enter centred (x = 3 in the classic 10-wide well).
    fn spawn_x(width: usize) -> i32 {
        (width as i32 - 4) / 2
    }
    pub fn handle_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('r') => self.reset(),
            KeyCode::Left => self.move_by(-1),
            KeyCode::Right => self.move_by(1),
            KeyCode::Down => self.step(),
            KeyCode::Up | KeyCode::Char(' ') => self.rotate(),
            _ => {}
        }
    }
    fn cells(&self, x: i32, y: i32, r: usize) -> [(i32, i32); 4] {
        SHAPES[self.piece].map(|(mut a, mut b)| {
            for _ in 0..r {
                (a, b) = (3 - b, a);
            }
            (x + a, y + b)
        })
    }
    fn fits(&self, x: i32, y: i32, r: usize) -> bool {
        self.cells(x, y, r).iter().all(|&(cx, cy)| {
            cx >= 0
                && cx < self.width as i32
                && cy >= 0
                && cy < self.height as i32
                && !self.board[cy as usize][cx as usize]
        })
    }
    pub fn move_by(&mut self, dx: i32) {
        if !self.over && self.fits(self.x + dx, self.y, self.rotation) {
            self.x += dx;
        }
    }
    pub fn rotate(&mut self) {
        let r = (self.rotation + 1) % 4;
        if !self.over && self.fits(self.x, self.y, r) {
            self.rotation = r;
        }
    }
    pub fn step(&mut self) {
        if self.over {
            return;
        }
        if self.fits(self.x, self.y + 1, self.rotation) {
            self.y += 1;
            return;
        }
        for (x, y) in self.cells(self.x, self.y, self.rotation) {
            self.board[y as usize][x as usize] = true;
        }
        let mut rows: Vec<_> = self
            .board
            .iter()
            .filter(|r| !r.iter().all(|v| *v))
            .cloned()
            .collect();
        let cleared = self.height - rows.len();
        for _ in 0..cleared {
            rows.insert(0, vec![false; self.width]);
        }
        self.board = rows;
        self.score += cleared as u32 * 100;
        self.piece = (self.piece + 1) % 7;
        self.x = Self::spawn_x(self.width);
        self.y = 0;
        self.rotation = 0;
        self.over = !self.fits(self.x, self.y, 0);
    }
    pub fn cells_now(&self) -> [(i32, i32); 4] {
        self.cells(self.x, self.y, self.rotation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn movement_stays_inside_well() {
        let mut game = Tetris::default();
        for _ in 0..20 {
            game.move_by(-1);
        }
        assert!(game.cells_now().iter().all(|(x, _)| *x >= 0));
    }

    #[test]
    fn completed_rows_clear_and_score() {
        for (w, h) in [(10, 20), (8, 16), (14, 28)] {
            let mut game = Tetris::new(w, h);
            game.board[h - 1] = vec![true; w];
            game.piece = 1;
            game.x = 0;
            game.y = (h - 2) as i32;
            game.step();
            assert_eq!(game.score, 100, "{w}x{h}");
            assert!(!game.board[0].iter().any(|cell| *cell));
            assert_eq!(game.board.len(), h);
        }
    }

    #[test]
    fn reset_keeps_the_well_size() {
        let mut game = Tetris::new(14, 28);
        game.reset();
        assert_eq!((game.width, game.height, game.x), (14, 28, 5));
    }
}
