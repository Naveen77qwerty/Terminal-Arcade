//! Chess against the CPU or a friend. Full rules: castling, en passant,
//! promotion (always to a queen), check, checkmate, stalemate, the
//! fifty-move rule and too little material to mate. The CPU searches with
//! alpha-beta.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crossterm::event::KeyCode;

use super::Level;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Player {
    White,
    Black,
}

impl Player {
    pub fn other(self) -> Self {
        match self {
            Self::White => Self::Black,
            Self::Black => Self::White,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub kind: Kind,
    pub owner: Player,
}

/// A move between two squares. Squares are numbered `rank * 8 + file` from a1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    pub from: usize,
    pub to: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Checkmate { winner: Player },
    Stalemate,
    FiftyMoves,
    NoMaterial,
}

const KNIGHT: [(i32, i32); 8] = [(1, 2), (2, 1), (2, -1), (1, -2), (-1, -2), (-2, -1), (-2, 1), (-1, 2)];
const KING: [(i32, i32); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];
const STRAIGHT: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
const DIAGONAL: [(i32, i32); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];
/// Centipawn values, indexed by `Kind`.
const VALUE: [i32; 6] = [100, 320, 330, 500, 900, 0];
const MATE: i32 = 100_000;
const INF: i32 = MATE + 1;

/// The square `(df, dr)` away from `sq`, if it is on the board.
fn offset(sq: usize, (df, dr): (i32, i32)) -> Option<usize> {
    let (f, r) = ((sq % 8) as i32 + df, (sq / 8) as i32 + dr);
    ((0..8).contains(&f) && (0..8).contains(&r)).then_some((r * 8 + f) as usize)
}

#[derive(Clone)]
pub struct Position {
    pub board: [Option<Piece>; 64],
    pub turn: Player,
    /// Castling rights: white king side, white queen side, black king side,
    /// black queen side.
    castle: [bool; 4],
    /// The square a pawn skipped over on the last move, if any.
    ep: Option<usize>,
    /// Half-moves since the last capture or pawn move.
    quiet: u32,
}

impl Default for Position {
    fn default() -> Self {
        use Kind::*;
        const BACK: [Kind; 8] = [Rook, Knight, Bishop, Queen, King, Bishop, Knight, Rook];
        let mut board = [None; 64];
        for (f, &kind) in BACK.iter().enumerate() {
            board[f] = Some(Piece { kind, owner: Player::White });
            board[8 + f] = Some(Piece { kind: Pawn, owner: Player::White });
            board[48 + f] = Some(Piece { kind: Pawn, owner: Player::Black });
            board[56 + f] = Some(Piece { kind, owner: Player::Black });
        }
        Self { board, turn: Player::White, castle: [true; 4], ep: None, quiet: 0 }
    }
}

impl Position {
    pub fn king(&self, owner: Player) -> Option<usize> {
        self.board.iter().position(|&p| p == Some(Piece { kind: Kind::King, owner }))
    }

    pub fn in_check(&self, owner: Player) -> bool {
        self.king(owner).is_some_and(|k| self.attacked(k, owner.other()))
    }

    /// Whether any piece of `by` attacks `sq`.
    fn attacked(&self, sq: usize, by: Player) -> bool {
        let is = |s: Option<usize>, kinds: &[Kind]| {
            s.and_then(|s| self.board[s]).is_some_and(|p| p.owner == by && kinds.contains(&p.kind))
        };
        // Pawns attack diagonally forward, so look diagonally back from `sq`.
        let back = if by == Player::White { -1 } else { 1 };
        if is(offset(sq, (-1, back)), &[Kind::Pawn]) || is(offset(sq, (1, back)), &[Kind::Pawn]) {
            return true;
        }
        if KNIGHT.iter().any(|&d| is(offset(sq, d), &[Kind::Knight]))
            || KING.iter().any(|&d| is(offset(sq, d), &[Kind::King]))
        {
            return true;
        }
        let slides = |dirs: &[(i32, i32)], kinds: &[Kind]| {
            dirs.iter().any(|&d| {
                let mut s = sq;
                while let Some(n) = offset(s, d) {
                    if let Some(p) = self.board[n] {
                        return p.owner == by && kinds.contains(&p.kind);
                    }
                    s = n;
                }
                false
            })
        };
        slides(&STRAIGHT, &[Kind::Rook, Kind::Queen]) || slides(&DIAGONAL, &[Kind::Bishop, Kind::Queen])
    }

    /// Moves that follow each piece's movement rules, including ones that
    /// leave the mover's own king in check.
    fn pseudo_moves(&self) -> Vec<Move> {
        let me = self.turn;
        let mut out = Vec::with_capacity(48);
        for from in 0..64 {
            let Some(p) = self.board[from].filter(|p| p.owner == me) else {
                continue;
            };
            let mut add = |to: usize| out.push(Move { from, to });
            match p.kind {
                Kind::Pawn => {
                    let (dir, start) = if me == Player::White { (1, 1) } else { (-1, 6) };
                    if let Some(one) = offset(from, (0, dir)).filter(|&s| self.board[s].is_none()) {
                        add(one);
                        if from / 8 == start
                            && let Some(two) = offset(one, (0, dir)).filter(|&s| self.board[s].is_none())
                        {
                            add(two);
                        }
                    }
                    for df in [-1, 1] {
                        if let Some(to) = offset(from, (df, dir))
                            && (self.board[to].is_some_and(|q| q.owner != me) || self.ep == Some(to))
                        {
                            add(to);
                        }
                    }
                }
                Kind::Knight | Kind::King => {
                    let steps = if p.kind == Kind::Knight { &KNIGHT } else { &KING };
                    for &d in steps {
                        if let Some(to) = offset(from, d).filter(|&s| self.board[s].is_none_or(|q| q.owner != me)) {
                            add(to);
                        }
                    }
                }
                _ => {
                    let dirs: &[(i32, i32)] = match p.kind {
                        Kind::Bishop => &DIAGONAL,
                        Kind::Rook => &STRAIGHT,
                        _ => &KING,
                    };
                    for &d in dirs {
                        let mut s = from;
                        while let Some(to) = offset(s, d) {
                            match self.board[to] {
                                None => add(to),
                                Some(q) => {
                                    if q.owner != me {
                                        add(to);
                                    }
                                    break;
                                }
                            }
                            s = to;
                        }
                    }
                }
            }
        }
        // Castling: the king may not castle out of or through check. Landing
        // in check is ruled out with every other move, in `legal_moves`.
        let (home, rights) = if me == Player::White { (4, [0, 1]) } else { (60, [2, 3]) };
        let them = me.other();
        if self.board[home] == Some(Piece { kind: Kind::King, owner: me }) && !self.attacked(home, them) {
            let empty = |squares: &[usize]| squares.iter().all(|&s| self.board[s].is_none());
            if self.castle[rights[0]] && empty(&[home + 1, home + 2]) && !self.attacked(home + 1, them) {
                out.push(Move { from: home, to: home + 2 });
            }
            if self.castle[rights[1]] && empty(&[home - 1, home - 2, home - 3]) && !self.attacked(home - 1, them) {
                out.push(Move { from: home, to: home - 2 });
            }
        }
        out
    }

    pub fn legal_moves(&self) -> Vec<Move> {
        let mut moves = self.pseudo_moves();
        moves.retain(|&m| !self.after(m).in_check(self.turn));
        moves
    }

    pub fn after(&self, m: Move) -> Self {
        let mut next = self.clone();
        next.play(m);
        next
    }

    /// Make a move, which must be legal.
    pub fn play(&mut self, m: Move) {
        let Some(p) = self.board[m.from] else {
            return;
        };
        let captured = self.board[m.to];
        self.board[m.to] = Some(p);
        self.board[m.from] = None;
        match p.kind {
            Kind::Pawn if self.ep == Some(m.to) => {
                // En passant: the captured pawn is beside the mover, not on `to`.
                let victim = if p.owner == Player::White { m.to - 8 } else { m.to + 8 };
                self.board[victim] = None;
            }
            Kind::Pawn if m.to / 8 == 0 || m.to / 8 == 7 => {
                self.board[m.to] = Some(Piece { kind: Kind::Queen, owner: p.owner });
            }
            Kind::King if m.from.abs_diff(m.to) == 2 => {
                let (rook_from, rook_to) = if m.to > m.from { (m.from + 3, m.from + 1) } else { (m.from - 4, m.from - 1) };
                self.board[rook_to] = self.board[rook_from].take();
            }
            _ => {}
        }
        self.ep = (p.kind == Kind::Pawn && m.from.abs_diff(m.to) == 16).then_some((m.from + m.to) / 2);
        // Moving the king or a rook, or capturing a rook at home, ends castling on that side.
        for (right, squares) in [(0, [4, 7]), (1, [4, 0]), (2, [60, 63]), (3, [60, 56])] {
            if squares.contains(&m.from) || squares.contains(&m.to) {
                self.castle[right] = false;
            }
        }
        self.quiet = if p.kind == Kind::Pawn || captured.is_some() { 0 } else { self.quiet + 1 };
        self.turn = self.turn.other();
    }

    pub fn outcome(&self) -> Option<Outcome> {
        if self.legal_moves().is_empty() {
            return Some(if self.in_check(self.turn) {
                Outcome::Checkmate { winner: self.turn.other() }
            } else {
                Outcome::Stalemate
            });
        }
        if self.quiet >= 100 {
            return Some(Outcome::FiftyMoves);
        }
        // Bare kings, or a king and one bishop or knight against a bare king.
        let mut minors = 0;
        for p in self.board.iter().flatten() {
            match p.kind {
                Kind::King => {}
                Kind::Knight | Kind::Bishop => minors += 1,
                _ => return None,
            }
        }
        (minors <= 1).then_some(Outcome::NoMaterial)
    }

    /// The position's value for the side to move, in centipawns: material,
    /// plus bonuses for central knights and bishops, advanced pawns, rooks on
    /// the seventh, and a sheltered king (or, in the endgame, a central one).
    fn evaluate(&self) -> i32 {
        let heavy: i32 = self
            .board
            .iter()
            .flatten()
            .filter(|p| !matches!(p.kind, Kind::Pawn | Kind::King))
            .map(|p| VALUE[p.kind as usize])
            .sum();
        let endgame = heavy <= 1600;
        let mut score = 0;
        for (sq, p) in self.board.iter().enumerate() {
            let Some(p) = p else { continue };
            let file = (sq % 8) as i32;
            let rank = (if p.owner == Player::White { sq / 8 } else { 7 - sq / 8 }) as i32;
            // 2 in the middle four squares, up to 14 in a corner.
            let edge = (2 * file - 7).abs() + (2 * (sq / 8) as i32 - 7).abs();
            let bonus = match p.kind {
                Kind::Pawn => 6 * rank + if (3..=4).contains(&file) && (2..=4).contains(&rank) { 12 } else { 0 },
                Kind::Knight => 24 - 3 * edge,
                Kind::Bishop => 12 - edge,
                Kind::Rook => if rank == 6 { 20 } else { 0 },
                Kind::Queen => 6 - edge / 2,
                Kind::King if endgame => 24 - 3 * edge,
                Kind::King if rank == 0 => if !(3..=5).contains(&file) { 20 } else { 0 },
                Kind::King => -15 * rank,
            };
            let v = VALUE[p.kind as usize] + bonus;
            score += if p.owner == Player::White { v } else { -v };
        }
        if self.turn == Player::White { score } else { -score }
    }

    /// Moves to search, likeliest best first: captures of the most valuable
    /// piece by the least valuable one, and promotions.
    fn ordered_moves(&self, captures_only: bool) -> Vec<Move> {
        let gain = |m: &Move| {
            let mover = self.board[m.from].map_or(Kind::Pawn, |p| p.kind);
            let victim = match self.board[m.to] {
                Some(v) => VALUE[v.kind as usize],
                None if mover == Kind::Pawn && self.ep == Some(m.to) => VALUE[0],
                None => 0,
            };
            let promotes = mover == Kind::Pawn && (m.to / 8 == 0 || m.to / 8 == 7);
            let promo = if promotes { VALUE[4] } else { 0 };
            if victim + promo == 0 { 0 } else { 10 * (victim + promo) - VALUE[mover as usize] / 10 }
        };
        let mut moves: Vec<(i32, Move)> = self.pseudo_moves().into_iter().map(|m| (gain(&m), m)).collect();
        if captures_only {
            moves.retain(|&(g, _)| g != 0);
        }
        moves.sort_by_key(|&(g, _)| -g);
        moves.into_iter().map(|(_, m)| m).collect()
    }
}

/// One CPU search. A deadline, if set, cuts it short.
struct Search {
    deadline: Option<Instant>,
    nodes: u32,
    stopped: bool,
}

impl Search {
    fn tick(&mut self) -> bool {
        self.nodes += 1;
        if self.nodes.is_multiple_of(1024) && self.deadline.is_some_and(|d| Instant::now() >= d) {
            self.stopped = true;
        }
        self.stopped
    }

    /// Negamax with alpha-beta pruning. Mates found sooner score higher.
    fn negamax(&mut self, pos: &Position, depth: u32, ply: i32, mut alpha: i32, beta: i32, quiesce: bool) -> i32 {
        if self.tick() {
            return 0;
        }
        if depth == 0 {
            return if quiesce { self.quiesce(pos, alpha, beta) } else { pos.evaluate() };
        }
        if pos.quiet >= 100 {
            return 0;
        }
        let mut any = false;
        for m in pos.ordered_moves(false) {
            let next = pos.after(m);
            if next.in_check(pos.turn) {
                continue;
            }
            any = true;
            let score = -self.negamax(&next, depth - 1, ply + 1, -beta, -alpha, quiesce);
            if score >= beta {
                return beta;
            }
            alpha = alpha.max(score);
        }
        if !any {
            return if pos.in_check(pos.turn) { ply - MATE } else { 0 };
        }
        alpha
    }

    /// Play out captures until the position is quiet, so the search never
    /// stops halfway through an exchange.
    fn quiesce(&mut self, pos: &Position, mut alpha: i32, beta: i32) -> i32 {
        if self.tick() {
            return 0;
        }
        let stand = pos.evaluate();
        if stand >= beta {
            return beta;
        }
        alpha = alpha.max(stand);
        for m in pos.ordered_moves(true) {
            let next = pos.after(m);
            if next.in_check(pos.turn) {
                continue;
            }
            let score = -self.quiesce(&next, -beta, -alpha);
            if score >= beta {
                return beta;
            }
            alpha = alpha.max(score);
        }
        alpha
    }
}

pub struct Chess {
    pub pos: Position,
    /// The side the CPU plays and how well, or `None` when two people take
    /// turns at the keyboard.
    pub cpu: Option<(Player, Level)>,
    pub cursor: usize,
    pub selected: Option<usize>,
    pub last: Option<Move>,
    pub outcome: Option<Outcome>,
    /// Half-moves played.
    pub moves: u32,
    seed: u64,
}

impl Default for Chess {
    fn default() -> Self {
        let mut game = Self {
            pos: Position::default(),
            cpu: Some((Player::Black, Level::Normal)),
            cursor: 0,
            selected: None,
            last: None,
            outcome: None,
            moves: 0,
            seed: SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64) | 1,
        };
        game.reset();
        game
    }
}

impl Chess {
    /// A new game; the opponent is kept.
    pub fn reset(&mut self) {
        self.pos = Position::default();
        self.selected = None;
        self.last = None;
        self.outcome = None;
        self.moves = 0;
        // Start on the king's pawn.
        self.cursor = if self.bottom() == Player::White { 12 } else { 52 };
    }

    /// The side you play against the CPU, or `None` against a friend.
    pub fn you(&self) -> Option<Player> {
        self.cpu.map(|(cpu, _)| cpu.other())
    }

    /// The side drawn at the bottom of the board: yours against the CPU,
    /// and White between friends.
    pub fn bottom(&self) -> Player {
        self.you().unwrap_or(Player::White)
    }

    pub fn cpu_to_move(&self) -> bool {
        self.outcome.is_none() && self.cpu.is_some_and(|(cpu, _)| cpu == self.pos.turn)
    }

    /// Arrows move the cursor as the board is drawn, the bottom side's way.
    pub fn handle_key(&mut self, key: KeyCode) {
        let s = if self.bottom() == Player::White { 1 } else { -1 };
        match key {
            KeyCode::Char('r') => self.reset(),
            KeyCode::Left | KeyCode::Char('a' | 'h') => self.nudge(-s, 0),
            KeyCode::Right | KeyCode::Char('d' | 'l') => self.nudge(s, 0),
            KeyCode::Up | KeyCode::Char('w' | 'k') => self.nudge(0, s),
            KeyCode::Down | KeyCode::Char('s' | 'j') => self.nudge(0, -s),
            KeyCode::Enter | KeyCode::Char(' ') => self.pick(),
            _ => {}
        }
    }

    fn nudge(&mut self, df: i32, dr: i32) {
        if let Some(sq) = offset(self.cursor, (df, dr)) {
            self.cursor = sq;
        }
    }

    /// Pick up a piece of the side to move under the cursor, or move the
    /// picked-up piece there.
    fn pick(&mut self) {
        if self.outcome.is_some() || self.cpu_to_move() {
            return;
        }
        let to = self.cursor;
        if let Some(from) = self.selected
            && self.pos.legal_moves().contains(&Move { from, to })
        {
            self.play(Move { from, to });
        } else if self.selected != Some(to) && self.pos.board[to].is_some_and(|p| p.owner == self.pos.turn) {
            self.selected = Some(to);
        } else {
            self.selected = None;
        }
    }

    /// Where the picked-up piece can go.
    pub fn targets(&self) -> Vec<usize> {
        let Some(from) = self.selected else {
            return Vec::new();
        };
        self.pos.legal_moves().into_iter().filter(|m| m.from == from).map(|m| m.to).collect()
    }

    pub fn play(&mut self, m: Move) {
        self.pos.play(m);
        self.last = Some(m);
        self.selected = None;
        self.moves += 1;
        self.outcome = self.pos.outcome();
    }

    pub fn cpu_move(&mut self) {
        let Some((_, level)) = self.cpu.filter(|_| self.cpu_to_move()) else {
            return;
        };
        if let Some(m) = self.choose(level) {
            self.play(m);
        }
    }

    /// Easy looks one move ahead and plays any move within a pawn and a half
    /// of its best, so it blunders. Normal looks two moves ahead and Hard
    /// four, both playing out exchanges at the end of the line. A 1.5 s
    /// deadline cuts the search short on slow machines.
    fn choose(&mut self, level: Level) -> Option<Move> {
        let mut moves = self.pos.legal_moves();
        // Shuffle so that equally good moves vary from game to game.
        for i in (1..moves.len()).rev() {
            let j = self.random() % (i + 1);
            moves.swap(i, j);
        }
        if level == Level::Easy {
            let scored: Vec<(Move, i32)> = moves.iter().map(|&m| (m, -self.pos.after(m).evaluate())).collect();
            let top = scored.iter().map(|&(_, s)| s).max()?;
            let good: Vec<Move> = scored.iter().filter(|&&(_, s)| s >= top - 150).map(|&(m, _)| m).collect();
            return Some(good[self.random() % good.len()]);
        }
        let max_depth = if level == Level::Normal { 2 } else { 4 };
        let mut search = Search { deadline: None, nodes: 0, stopped: false };
        let mut best = *moves.first()?;
        for depth in 1..=max_depth {
            // Depth 1 always finishes, so there is always a move.
            if depth == 2 {
                search.deadline = Some(Instant::now() + Duration::from_millis(1500));
            }
            let (mut alpha, mut found) = (-INF, best);
            for &m in &moves {
                let score = -search.negamax(&self.pos.after(m), depth - 1, 1, -INF, -alpha, true);
                if search.stopped {
                    break;
                }
                if score > alpha {
                    (alpha, found) = (score, m);
                }
            }
            if search.stopped {
                break;
            }
            best = found;
            // Search the best move first next time round.
            moves.retain(|&m| m != best);
            moves.insert(0, best);
            if alpha >= MATE - 100 {
                break;
            }
        }
        Some(best)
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

    /// A position from the board, side-to-move, castling and en passant
    /// fields of a FEN string.
    fn fen(s: &str) -> Position {
        let f: Vec<&str> = s.split_whitespace().collect();
        let mut board = [None; 64];
        for (i, row) in f[0].split('/').enumerate() {
            let mut file = 0;
            for c in row.chars() {
                if let Some(n) = c.to_digit(10) {
                    file += n as usize;
                    continue;
                }
                let kind = match c.to_ascii_lowercase() {
                    'p' => Kind::Pawn,
                    'n' => Kind::Knight,
                    'b' => Kind::Bishop,
                    'r' => Kind::Rook,
                    'q' => Kind::Queen,
                    _ => Kind::King,
                };
                let owner = if c.is_ascii_uppercase() { Player::White } else { Player::Black };
                board[(7 - i) * 8 + file] = Some(Piece { kind, owner });
                file += 1;
            }
        }
        let castle = ['K', 'Q', 'k', 'q'].map(|c| f[2].contains(c));
        let ep = (f[3] != "-").then(|| {
            let b = f[3].as_bytes();
            (b[1] - b'1') as usize * 8 + (b[0] - b'a') as usize
        });
        let turn = if f[1] == "w" { Player::White } else { Player::Black };
        Position { board, turn, castle, ep, quiet: 0 }
    }

    fn sq(name: &str) -> usize {
        let b = name.as_bytes();
        (b[1] - b'1') as usize * 8 + (b[0] - b'a') as usize
    }

    fn perft(pos: &Position, depth: u32) -> u64 {
        if depth == 0 {
            return 1;
        }
        pos.legal_moves().into_iter().map(|m| perft(&pos.after(m), depth - 1)).sum()
    }

    /// Move counts from the standard perft suite. None of these reach a
    /// promotion, which here is always to a queen.
    #[test]
    fn move_generation_matches_perft() {
        assert_eq!(perft(&Position::default(), 3), 8902);
        // "Kiwipete": castling, en passant and pins.
        let kiwipete = fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -");
        assert_eq!(perft(&kiwipete, 1), 48);
        assert_eq!(perft(&kiwipete, 2), 2039);
        // Discovered checks and en passant along a rank.
        let rook_pins = fen("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -");
        assert_eq!(perft(&rook_pins, 3), 2812);
    }

    #[test]
    fn castling_moves_the_rook_and_ends_the_rights() {
        let mut pos = fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq -");
        pos.play(Move { from: sq("e1"), to: sq("g1") });
        assert_eq!(pos.board[sq("f1")].map(|p| p.kind), Some(Kind::Rook));
        assert_eq!(pos.board[sq("h1")], None);
        assert_eq!(pos.castle, [false, false, true, true]);
        // A rook on its way to the king can't be passed through check.
        let pos = fen("r3k2r/8/8/8/8/8/5r2/R3K2R w KQkq -");
        assert!(!pos.legal_moves().contains(&Move { from: sq("e1"), to: sq("g1") }));
    }

    #[test]
    fn en_passant_removes_the_passed_pawn() {
        let mut pos = fen("4k3/8/8/3pP3/8/8/8/4K3 w - d6");
        pos.play(Move { from: sq("e5"), to: sq("d6") });
        assert_eq!(pos.board[sq("d5")], None);
        assert_eq!(pos.board[sq("d6")].map(|p| p.kind), Some(Kind::Pawn));
    }

    #[test]
    fn pawns_promote_to_queens() {
        let mut pos = fen("4k3/1P6/8/8/8/8/8/4K3 w - -");
        pos.play(Move { from: sq("b7"), to: sq("b8") });
        assert_eq!(pos.board[sq("b8")].map(|p| p.kind), Some(Kind::Queen));
    }

    #[test]
    fn outcomes() {
        let mated = fen("R5k1/5ppp/8/8/8/8/8/6K1 b - -");
        assert_eq!(mated.outcome(), Some(Outcome::Checkmate { winner: Player::White }));
        let stalemate = fen("7k/5Q2/6K1/8/8/8/8/8 b - -");
        assert_eq!(stalemate.outcome(), Some(Outcome::Stalemate));
        let bare = fen("7k/8/6K1/8/8/8/8/2B5 b - -");
        assert_eq!(bare.outcome(), Some(Outcome::NoMaterial));
        assert_eq!(Position::default().outcome(), None);
    }

    fn cpu_on(fen_str: &str, level: Level) -> Chess {
        let pos = fen(fen_str);
        Chess { cpu: Some((pos.turn, level)), pos, seed: 99, ..Chess::default() }
    }

    #[test]
    fn normal_and_hard_mate_in_one_and_take_a_free_queen() {
        for level in [Level::Normal, Level::Hard] {
            let mut game = cpu_on("6k1/5ppp/8/8/8/8/8/R5K1 w - -", level);
            game.cpu_move();
            assert_eq!(game.outcome, Some(Outcome::Checkmate { winner: Player::White }), "{level:?}");
            let mut game = cpu_on("4k3/8/8/3q4/8/8/3R4/4K3 w - -", level);
            game.cpu_move();
            assert_eq!(game.last, Some(Move { from: sq("d2"), to: sq("d5") }), "{level:?}");
        }
    }

    #[test]
    fn normal_sees_a_defended_piece() {
        // Rxd5 would win a knight but lose the rook to the pawn on e6.
        let mut game = cpu_on("4k3/8/4p3/3n4/8/8/3R4/4K3 w - -", Level::Normal);
        game.cpu_move();
        assert_ne!(game.last.map(|m| m.to), Some(sq("d5")));
    }

    #[test]
    fn hard_finds_a_mate_in_two() {
        // 1. Ra7 (or Rb7) and the other rook mates on the back rank.
        let mut game = cpu_on("6k1/8/8/8/8/8/R7/1R4K1 w - -", Level::Hard);
        game.cpu_move();
        let reply = game.pos.legal_moves()[0];
        game.play(reply);
        game.cpu_move();
        assert_eq!(game.outcome, Some(Outcome::Checkmate { winner: Player::White }));
    }

    #[test]
    fn you_move_by_picking_a_piece_then_a_square() {
        let mut game = Chess::default();
        assert_eq!(game.cursor, sq("e2"));
        game.handle_key(KeyCode::Enter);
        assert_eq!(game.targets(), vec![sq("e3"), sq("e4")]);
        game.handle_key(KeyCode::Up);
        game.handle_key(KeyCode::Up);
        game.handle_key(KeyCode::Enter);
        assert_eq!(game.last, Some(Move { from: sq("e2"), to: sq("e4") }));
        assert!(game.cpu_to_move());
        // Your keys do nothing while the CPU is to move.
        game.handle_key(KeyCode::Enter);
        assert_eq!(game.selected, None);
        game.cpu_move();
        assert_eq!((game.moves, game.pos.turn), (2, Player::White));
    }

    #[test]
    fn playing_black_flips_the_arrows_and_the_cpu_opens() {
        let mut game = Chess { cpu: Some((Player::White, Level::Easy)), ..Chess::default() };
        game.reset();
        assert_eq!(game.cursor, sq("e7"));
        game.handle_key(KeyCode::Up);
        game.handle_key(KeyCode::Right);
        assert_eq!(game.cursor, sq("d6"));
        assert!(game.cpu_to_move());
        game.handle_key(KeyCode::Char('r'));
        assert_eq!(game.cpu, Some((Player::White, Level::Easy)), "restart keeps the opponent");
    }

    #[test]
    fn friends_take_turns_with_white_at_the_bottom() {
        let mut game = Chess { cpu: None, ..Chess::default() };
        game.reset();
        assert_eq!((game.cursor, game.you()), (sq("e2"), None));
        for key in [KeyCode::Enter, KeyCode::Up, KeyCode::Up, KeyCode::Enter] {
            game.handle_key(key);
        }
        assert_eq!((game.pos.turn, game.cpu_to_move()), (Player::Black, false), "nobody plays for Black");
        // Black's pawn, with the arrows still the way White sees the board.
        for key in [KeyCode::Up, KeyCode::Up, KeyCode::Up, KeyCode::Enter] {
            game.handle_key(key);
        }
        assert_eq!(game.selected, Some(sq("e7")), "Black picks up its own piece");
        for key in [KeyCode::Down, KeyCode::Down, KeyCode::Enter] {
            game.handle_key(key);
        }
        assert_eq!((game.last, game.pos.turn), (Some(Move { from: sq("e7"), to: sq("e5") }), Player::White));
        // White cannot touch Black's pieces.
        game.handle_key(KeyCode::Enter);
        assert_eq!(game.selected, None);
        game.cpu_move();
        assert_eq!(game.moves, 2, "the CPU never moves");
    }
}
