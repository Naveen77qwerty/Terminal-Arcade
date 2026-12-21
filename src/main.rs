use std::{error::Error, io, time::Duration};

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
}

struct App {
    screen: Screen,
    selected: usize,
    message: Option<String>,
    running: bool,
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
            KeyCode::Enter => app.message = Some(format!("{} is coming soon", GAMES[app.selected])),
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
