use super::{
    pixels::Canvas,
    theme::{ACCENT, CORAL, GOLD, INK, MUTED, TEXT, bold, caption, center, fg, fill, mix, put, stats},
};
use crate::games::chess::{Chess, Kind, Outcome, Player};
use ratatui::{
    Frame,
    layout::Rect,
    style::Color,
    text::{Line, Span},
};

pub const KEYS: &[(&str, &str)] = &[
    ("←↑↓→", "move"),
    ("enter", "pick up/put down"),
    ("r", "restart"),
    ("esc", "library"),
    ("q", "quit"),
];

pub const LIGHT: Color = Color::Rgb(146, 156, 180);
pub const DARK: Color = Color::Rgb(92, 100, 128);
pub const WHITE_PIECE: Color = Color::Rgb(250, 250, 255);
pub const BLACK_PIECE: Color = Color::Rgb(20, 20, 28);
const LAST: Color = Color::Rgb(200, 205, 110);
const EDGE: Color = Color::Rgb(150, 160, 200);
/// Square width and height, largest first. Squares from 8×4 up show pieces
/// as pixel art; smaller ones use chess glyphs.
const SIZES: [(u16, u16); 5] = [(10, 5), (8, 4), (6, 3), (4, 2), (3, 1)];

pub fn status(g: &Chess) -> Line<'static> {
    match g.outcome {
        Some(o) => stats(&[("RESULT", result(g, o).into())]),
        None => stats(&[("YOU", side(g.you()).into()), ("MOVE", (g.moves / 2 + 1).to_string())]),
    }
}

fn side(p: Player) -> &'static str {
    match p {
        Player::White => "WHITE",
        Player::Black => "BLACK",
    }
}

fn result(g: &Chess, o: Outcome) -> &'static str {
    match o {
        Outcome::Checkmate { winner } if winner == g.you() => "YOU WIN",
        Outcome::Checkmate { .. } => "CPU WINS",
        _ => "DRAW",
    }
}

pub fn glyph(kind: Kind) -> &'static str {
    match kind {
        Kind::King => "♚",
        Kind::Queen => "♛",
        Kind::Rook => "♜",
        Kind::Bishop => "♝",
        Kind::Knight => "♞",
        Kind::Pawn => "♟",
    }
}

pub fn piece_color(p: Player) -> Color {
    if p == Player::White { WHITE_PIECE } else { BLACK_PIECE }
}

/// The board with your side at the bottom, rank and file labels around it,
/// and a line under it saying whose move it is. The cursor square is mint,
/// the picked-up piece gold, the last move lime, and a king in check red;
/// dots mark where the picked-up piece can go.
pub fn render(frame: &mut Frame, area: Rect, g: &Chess, ms: u64) {
    let found = SIZES.iter().find_map(|&(cw, ch)| center(area, 8 * cw + 6, 8 * ch + 4).map(|r| (r, cw, ch)));
    let Some((stage, cw, ch)) = found else {
        return super::too_small(frame, area, (8 * 3 + 6, 8 + 4));
    };
    let you = g.you();
    let caption = g.outcome.map(|o| {
        let color = match o {
            Outcome::Checkmate { winner } if winner == you => ACCENT,
            Outcome::Checkmate { .. } => CORAL,
            _ => GOLD,
        };
        caption(result(g, o), "r restart", color)
    });
    let board = Rect::new(stage.x + 2, stage.y, 8 * cw + 2, 8 * ch + 2);
    let block = super::board_block(EDGE, caption);
    let inner = block.inner(board);
    frame.render_widget(block, board);
    let buf = frame.buffer_mut();
    let flip = you == Player::Black;
    let targets = g.targets();
    let check = g.pos.king(g.pos.turn).filter(|_| g.pos.in_check(g.pos.turn));
    for row in 0..8u16 {
        for col in 0..8u16 {
            let (r, c) = (row as usize, col as usize);
            let sq = if flip { r * 8 + 7 - c } else { (7 - r) * 8 + c };
            let piece = g.pos.board[sq];
            let base = if (sq / 8 + sq % 8) % 2 == 0 { DARK } else { LIGHT };
            let bg = if sq == g.cursor {
                mix(base, ACCENT, 0.7)
            } else if g.selected == Some(sq) {
                mix(base, GOLD, 0.6)
            } else if check == Some(sq) {
                mix(base, CORAL, 0.75)
            } else if piece.is_some() && targets.contains(&sq) {
                mix(base, CORAL, 0.4)
            } else if g.last.is_some_and(|m| m.from == sq || m.to == sq) {
                mix(base, LAST, 0.4)
            } else {
                base
            };
            let rect = Rect::new(inner.x + col * cw, inner.y + row * ch, cw, ch);
            let dot = piece.is_none() && targets.contains(&sq);
            if cw >= 8 {
                let mut cv = Canvas::new(rect);
                cv.rect(0, 0, cv.w, cv.h, bg);
                if let Some(p) = piece {
                    sprite(&mut cv, p.kind, p.owner);
                } else if dot {
                    cv.rect(cv.w / 2 - 1, cv.h / 2 - 1, 2, 2, mix(bg, INK, 0.55));
                }
                cv.draw(buf, rect);
            } else {
                fill(buf, rect, bg);
                let (x, y) = (rect.x + (cw - 1) / 2, rect.y + ch / 2);
                if let Some(p) = piece {
                    put(buf, rect, x, y, glyph(p.kind), bold(piece_color(p.owner)).bg(bg));
                } else if dot {
                    put(buf, rect, x, y, "•", fg(mix(bg, INK, 0.55)).bg(bg));
                }
            }
        }
        let rank = if flip { row + 1 } else { 8 - row };
        put(buf, stage, stage.x, inner.y + row * ch + ch / 2, &rank.to_string(), fg(MUTED));
    }
    for col in 0..8u16 {
        let file = (if flip { b'h' - col as u8 } else { b'a' + col as u8 }) as char;
        put(buf, stage, inner.x + col * cw + (cw - 1) / 2, board.bottom(), &file.to_string(), fg(MUTED));
    }
    let message = Line::from(message(g, ms));
    let x = area.x + area.width.saturating_sub(message.width() as u16) / 2;
    buf.set_line(x, board.bottom() + 1, &message, area.right() - x);
}

fn message(g: &Chess, ms: u64) -> Vec<Span<'static>> {
    let replay = Span::styled("  r to replay", fg(MUTED));
    let say = |text: &'static str, color: Color, rest: &'static str| {
        vec![Span::styled(text, bold(color)), Span::styled(rest, fg(MUTED))]
    };
    match g.outcome {
        Some(Outcome::Checkmate { winner }) if winner == g.you() => {
            vec![Span::styled("Checkmate · you win!", bold(ACCENT)), replay]
        }
        Some(Outcome::Checkmate { .. }) => vec![Span::styled("Checkmate · the CPU wins", bold(CORAL)), replay],
        Some(Outcome::Stalemate) => vec![Span::styled("Stalemate · draw", bold(GOLD)), replay],
        Some(Outcome::FiftyMoves) => vec![Span::styled("Draw by the fifty-move rule", bold(GOLD)), replay],
        Some(Outcome::NoMaterial) => vec![Span::styled("Draw · nobody can mate", bold(GOLD)), replay],
        // Dots fill in while it thinks; the width stays fixed so nothing shifts.
        None if g.cpu_to_move() => vec![
            Span::styled("CPU", bold(TEXT)),
            Span::styled(format!(" is thinking{:<3}", ".".repeat((ms / 150 % 4) as usize)), fg(MUTED)),
        ],
        None if g.pos.in_check(g.you()) => say("Check!", CORAL, " · your move"),
        None if g.selected.is_some() => say("Where to?", TEXT, " · enter to move"),
        None => say("Your move", TEXT, " · enter picks up a piece"),
    }
}

/// Pieces as 8×8 pixel art, `#` for the body.
const SPRITES: [[&str; 8]; 6] = [
    // Pawn
    ["........", "...##...", "..####..", "..####..", "...##...", "..####..", ".######.", "........"],
    // Knight
    ["........", "...##.#.", "..#####.", ".######.", ".##.###.", "....###.", "..#####.", "........"],
    // Bishop
    ["...##...", "..####..", "..##.#..", "..####..", "...##...", "..####..", ".######.", "........"],
    // Rook
    ["........", ".##..##.", ".######.", "..####..", "..####..", "..####..", ".######.", "........"],
    // Queen
    ["...##...", ".#.##.#.", ".######.", "..####..", "...##...", "..####..", ".######.", "........"],
    // King
    ["...##...", "..####..", "...##...", ".######.", "..####..", "..####..", ".######.", "........"],
];

fn sprite(cv: &mut Canvas, kind: Kind, owner: Player) {
    let (ox, oy) = ((cv.w - 8) / 2, (cv.h - 8) / 2);
    for (y, row) in SPRITES[kind as usize].iter().enumerate() {
        for (x, px) in row.bytes().enumerate() {
            if px == b'#' {
                cv.set(ox + x as i32, oy + y as i32, piece_color(owner));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    fn screen(g: &Chess, w: u16, h: u16) -> String {
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| render(f, f.area(), g, 0)).unwrap();
        t.backend().buffer().content().iter().map(|c| c.symbol()).collect()
    }

    #[test]
    fn small_boards_use_glyphs_and_label_the_files() {
        let text = screen(&Chess::default(), 38, 12);
        assert!(!text.contains("too small"));
        assert_eq!(text.matches('♟').count(), 16);
        assert!(text.contains("Your move"));
        assert!(text.contains("a  b  c  d  e  f  g  h"));
    }

    #[test]
    fn large_boards_draw_pieces_as_pixels() {
        let text = screen(&Chess::default(), 120, 44);
        assert!(!text.contains('♟'));
        assert!(text.contains('▀'));
    }

    #[test]
    fn every_sprite_fits_its_box() {
        for rows in SPRITES {
            assert!(rows.iter().all(|r| r.len() == 8));
        }
    }
}
