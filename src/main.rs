use std::{
    error::Error,
    io,
    time::{Duration, Instant},
};

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Frame, Terminal,
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Welcome,
    Library,
    TicTacToe,
    Tetris,
}

struct App {
    screen: Screen,
    selected: usize,
    message: Option<String>,
    running: bool,
    board: [char; 9],
    turn: char,
    outcome: Option<char>,
    tetris: [[bool; 10]; 20],
    piece: usize,
    px: i32,
    py: i32,
    rotation: usize,
    tetris_over: bool,
    score: u32,
    last_drop: Instant,
}

const GAMES: [&str; 6] = [
    "Snake",
    "Tic-Tac-Toe",
    "Pong",
    "Tetris",
    "2048",
    "Minesweeper",
];
const ACCENT: Color = Color::Rgb(80, 220, 180);

fn main() -> Result<(), Box<dyn Error>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = run(&mut terminal);
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    result?;
    Ok(())
}

fn run(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> io::Result<()> {
    let mut app = App {
        screen: Screen::Welcome,
        selected: 0,
        message: None,
        running: true,
        board: [' '; 9],
        turn: 'X',
        outcome: None,
        tetris: [[false; 10]; 20],
        piece: 0,
        px: 3,
        py: 0,
        rotation: 0,
        tetris_over: false,
        score: 0,
        last_drop: Instant::now(),
    };
    while app.running {
        terminal.draw(|frame| render(frame, &app))?;
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Release {
                    handle_key(&mut app, key.code);
                }
            }
        }
        if app.screen == Screen::Tetris && app.last_drop.elapsed() >= Duration::from_millis(650) {
            tetris_step(&mut app);
            app.last_drop = Instant::now();
        }
    }
    Ok(())
}

fn handle_key(app: &mut App, key: KeyCode) {
    if app.message.is_some() {
        app.message = None;
        return;
    }
    match app.screen {
        Screen::Welcome => match key {
            KeyCode::Enter | KeyCode::Char(' ') => app.screen = Screen::Library,
            KeyCode::Char('q') | KeyCode::Esc => app.running = false,
            _ => {}
        },
        Screen::Library => match key {
            KeyCode::Esc | KeyCode::Backspace => app.screen = Screen::Welcome,
            KeyCode::Char('q') => app.running = false,
            KeyCode::Left | KeyCode::Char('h') if app.selected % 3 > 0 => app.selected -= 1,
            KeyCode::Right | KeyCode::Char('l') if app.selected % 3 < 2 => app.selected += 1,
            KeyCode::Up | KeyCode::Char('k') if app.selected >= 3 => app.selected -= 3,
            KeyCode::Down | KeyCode::Char('j') if app.selected + 3 < GAMES.len() => {
                app.selected += 3
            }
            KeyCode::Enter if app.selected == 1 => {
                app.board = [' '; 9];
                app.turn = 'X';
                app.outcome = None;
                app.screen = Screen::TicTacToe;
            }
            KeyCode::Enter if app.selected == 3 => {
                reset_tetris(app);
                app.screen = Screen::Tetris;
            }
            KeyCode::Enter => app.message = Some(format!("{} is coming soon", GAMES[app.selected])),
            _ => {}
        },
        Screen::TicTacToe => match key {
            KeyCode::Esc => app.screen = Screen::Library,
            KeyCode::Char('q') => app.running = false,
            KeyCode::Char('r') => {
                app.board = [' '; 9];
                app.turn = 'X';
                app.outcome = None;
            }
            KeyCode::Left | KeyCode::Right | KeyCode::Up | KeyCode::Down => {}
            KeyCode::Char(c @ '1'..='9') if app.outcome.is_none() => {
                let index = c as usize - '1' as usize;
                if app.board[index] == ' ' {
                    app.board[index] = app.turn;
                    app.outcome = game_outcome(&app.board);
                    if app.outcome.is_none() {
                        app.turn = if app.turn == 'X' { 'O' } else { 'X' };
                    }
                }
            }
            _ => {}
        },
        Screen::Tetris => match key {
            KeyCode::Esc => app.screen = Screen::Library,
            KeyCode::Char('q') => app.running = false,
            KeyCode::Char('r') => reset_tetris(app),
            KeyCode::Left => tetris_move(app, -1),
            KeyCode::Right => tetris_move(app, 1),
            KeyCode::Down => tetris_step(app),
            KeyCode::Up | KeyCode::Char(' ') => tetris_rotate(app),
            _ => {}
        },
    }
}

fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let outer = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(ACCENT));
    frame.render_widget(outer, area);
    let inner = Rect {
        x: area.x.saturating_add(1),
        y: area.y.saturating_add(1),
        width: area.width.saturating_sub(2),
        height: area.height.saturating_sub(2),
    };
    match app.screen {
        Screen::Welcome => welcome(frame, inner),
        Screen::Library => library(frame, inner, app.selected),
        Screen::TicTacToe => tic_tac_toe(frame, inner, app),
        Screen::Tetris => tetris_ui(frame, inner, app),
    }
    if let Some(message) = &app.message {
        popup(frame, area, message);
    }
}

fn welcome(frame: &mut Frame, area: Rect) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(3),
        ])
        .split(area);
    frame.render_widget(
        Paragraph::new("TERMINAL ARCADE  •  RUST / RATATUI")
            .style(Style::default().fg(ACCENT).add_modifier(Modifier::BOLD))
            .alignment(Alignment::Center),
        rows[0],
    );
    let panel = Block::default()
        .title(" Welcome ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));
    let body = vec![
        Line::from(""),
        Line::from(Span::styled(
            "A little arcade, right in your terminal.",
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from("Choose a game, learn its controls, and play a round."),
        Line::from("Each game will have a layout built for the way it plays."),
        Line::from(""),
        Line::from(Span::styled(
            "Press ENTER to browse games",
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        )),
    ];
    frame.render_widget(
        Paragraph::new(body)
            .block(panel)
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true }),
        rows[1],
    );
    frame.render_widget(
        Paragraph::new("[Enter] Browse   [Q] Quit")
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::Gray)),
        rows[2],
    );
}

fn library(frame: &mut Frame, area: Rect, selected: usize) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(6),
            Constraint::Length(3),
        ])
        .split(area);
    frame.render_widget(
        Paragraph::new("GAME LIBRARY")
            .alignment(Alignment::Center)
            .style(Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)),
        rows[0],
    );
    let grid = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Ratio(1, 2), Constraint::Ratio(1, 2)])
        .split(rows[1]);
    for row in 0..2 {
        let cells = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Ratio(1, 3); 3])
            .split(grid[row]);
        for col in 0..3 {
            let index = row * 3 + col;
            let active = index == selected;
            let block = Block::default()
                .title(format!(" {} ", if active { "▶ SELECTED" } else { "GAME" }))
                .borders(Borders::ALL)
                .border_style(Style::default().fg(if active { ACCENT } else { Color::DarkGray }));
            let text = Paragraph::new(format!("{}\n\nReady to play", GAMES[index]))
                .alignment(Alignment::Center)
                .block(block)
                .style(Style::default().fg(if active { Color::White } else { Color::Gray }));
            frame.render_widget(text, cells[col]);
        }
    }
    frame.render_widget(
        Paragraph::new("[Arrows / HJKL] Select   [Enter] Open   [Esc] Home   [Q] Quit")
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::Gray)),
        rows[2],
    );
}

fn popup(frame: &mut Frame, area: Rect, message: &str) {
    let width = area.width.min(42);
    let height = 5;
    let rect = Rect {
        x: area.x + area.width.saturating_sub(width) / 2,
        y: area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    };
    frame.render_widget(Clear, rect);
    frame.render_widget(
        Paragraph::new(format!("{message}\n\nPress any key"))
            .alignment(Alignment::Center)
            .block(
                Block::default()
                    .title(" Notice ")
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(ACCENT)),
            ),
        rect,
    );
}

fn game_outcome(board: &[char; 9]) -> Option<char> {
    const LINES: [[usize; 3]; 8] = [
        [0, 1, 2],
        [3, 4, 5],
        [6, 7, 8],
        [0, 3, 6],
        [1, 4, 7],
        [2, 5, 8],
        [0, 4, 8],
        [2, 4, 6],
    ];
    for [a, b, c] in LINES {
        if board[a] != ' ' && board[a] == board[b] && board[b] == board[c] {
            return Some(board[a]);
        }
    }
    if board.iter().all(|cell| *cell != ' ') {
        Some('D')
    } else {
        None
    }
}

const SHAPES: [[(i32, i32); 4]; 7] = [
    [(0, 1), (1, 1), (2, 1), (3, 1)],
    [(1, 0), (2, 0), (1, 1), (2, 1)],
    [(1, 0), (0, 1), (1, 1), (2, 1)],
    [(1, 0), (2, 0), (0, 1), (1, 1)],
    [(0, 0), (1, 0), (1, 1), (2, 1)],
    [(0, 0), (0, 1), (1, 1), (2, 1)],
    [(2, 0), (0, 1), (1, 1), (2, 1)],
];
fn reset_tetris(app: &mut App) {
    app.tetris = [[false; 10]; 20];
    app.piece = 0;
    app.px = 3;
    app.py = 0;
    app.rotation = 0;
    app.tetris_over = false;
    app.score = 0;
    app.last_drop = Instant::now();
}
fn cells(app: &App) -> [(i32, i32); 4] {
    SHAPES[app.piece].map(|(x, y)| {
        let (mut x, mut y) = (x, y);
        for _ in 0..app.rotation {
            (x, y) = (3 - y, x);
        }
        (app.px + x, app.py + y)
    })
}
fn fits(app: &App, dx: i32, dy: i32, rot: usize) -> bool {
    let test = App {
        piece: app.piece,
        px: app.px + dx,
        py: app.py + dy,
        rotation: rot,
        ..dummy_app()
    };
    cells(&test)
        .iter()
        .all(|&(x, y)| x >= 0 && x < 10 && y < 20 && (y < 0 || !app.tetris[y as usize][x as usize]))
}
fn dummy_app() -> App {
    App {
        screen: Screen::Tetris,
        selected: 0,
        message: None,
        running: true,
        board: [' '; 9],
        turn: 'X',
        outcome: None,
        tetris: [[false; 10]; 20],
        piece: 0,
        px: 0,
        py: 0,
        rotation: 0,
        tetris_over: false,
        score: 0,
        last_drop: Instant::now(),
    }
}
fn tetris_move(app: &mut App, dx: i32) {
    if !app.tetris_over && fits(app, dx, 0, app.rotation) {
        app.px += dx;
    }
}
fn tetris_rotate(app: &mut App) {
    let r = (app.rotation + 1) % 4;
    if !app.tetris_over && fits(app, 0, 0, r) {
        app.rotation = r;
    }
}
fn tetris_step(app: &mut App) {
    if app.tetris_over {
        return;
    }
    if fits(app, 0, 1, app.rotation) {
        app.py += 1;
        return;
    }
    for (x, y) in cells(app) {
        if y >= 0 && y < 20 {
            app.tetris[y as usize][x as usize] = true;
        }
    }
    let mut kept = Vec::new();
    let mut cleared = 0;
    for row in app.tetris {
        if row.iter().all(|v| *v) {
            cleared += 1
        } else {
            kept.push(row)
        }
    }
    for _ in 0..cleared {
        kept.insert(0, [false; 10]);
    }
    app.tetris = kept.try_into().unwrap_or([[false; 10]; 20]);
    app.score += cleared * 100;
    app.piece = (app.piece + 1) % 7;
    app.px = 3;
    app.py = 0;
    app.rotation = 0;
    if !fits(app, 0, 0, 0) {
        app.tetris_over = true;
    }
}
fn tetris_ui(frame: &mut Frame, area: Rect, app: &App) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(3),
        ])
        .split(area);
    frame.render_widget(
        Paragraph::new("TETRIS")
            .alignment(Alignment::Center)
            .style(Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)),
        rows[0],
    );
    let board = Block::default()
        .title(format!(" Board  •  Score: {} ", app.score))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(ACCENT));
    let mut lines = Vec::new();
    for y in 0..20 {
        let mut spans = vec![Span::raw(" ")];
        for x in 0..10 {
            let falling = !app.tetris_over && cells(app).contains(&(x as i32, y as i32));
            let occupied = app.tetris[y][x] || falling;
            spans.push(Span::styled(
                if occupied { "██" } else { "  " },
                Style::default().fg(if falling { ACCENT } else { Color::Blue }),
            ));
        }
        lines.push(Line::from(spans));
    }
    let layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(22), Constraint::Length(28)])
        .split(rows[1]);
    frame.render_widget(Paragraph::new(lines).block(board), layout[0]);
    let text = if app.tetris_over {
        "GAME OVER\n\n[R] Restart\n[Esc] Library".to_string()
    } else {
        "← → Move\n↑ / Space Rotate\n↓ Soft drop\n[R] Restart\n[Esc] Library".to_string()
    };
    frame.render_widget(
        Paragraph::new(text)
            .block(Block::default().title(" Controls ").borders(Borders::ALL))
            .style(Style::default().fg(Color::Gray)),
        layout[1],
    );
    frame.render_widget(
        Paragraph::new(if app.tetris_over {
            "Game over"
        } else {
            "Piece falls automatically"
        })
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::Gray)),
        rows[2],
    );
}

fn tic_tac_toe(frame: &mut Frame, area: Rect, app: &App) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(9),
            Constraint::Length(3),
        ])
        .split(area);
    frame.render_widget(
        Paragraph::new("TIC-TAC-TOE")
            .alignment(Alignment::Center)
            .style(Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)),
        rows[0],
    );
    let cells = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Ratio(1, 3); 3])
        .split(rows[1]);
    for row in 0..3 {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Ratio(1, 3); 3])
            .split(cells[row]);
        for col in 0..3 {
            let i = row * 3 + col;
            let value = if app.board[i] == ' ' {
                (i + 1).to_string()
            } else {
                app.board[i].to_string()
            };
            let color = match app.board[i] {
                'X' => ACCENT,
                'O' => Color::LightRed,
                _ => Color::Gray,
            };
            frame.render_widget(
                Paragraph::new(value)
                    .alignment(Alignment::Center)
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_style(Style::default().fg(Color::DarkGray)),
                    )
                    .style(Style::default().fg(color).add_modifier(Modifier::BOLD)),
                cols[col],
            );
        }
    }
    let status = match app.outcome {
        Some('D') => "Draw!  [R] Replay   [Esc] Library".to_string(),
        Some(winner) => format!("{winner} wins!  [R] Replay   [Esc] Library"),
        _ => format!(
            "{}'s turn — press a number 1–9   [R] Restart   [Esc] Library",
            app.turn
        ),
    };
    frame.render_widget(
        Paragraph::new(status)
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::Gray)),
        rows[2],
    );
}
