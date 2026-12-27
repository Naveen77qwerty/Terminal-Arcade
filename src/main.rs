mod app;
mod games;
mod input;
mod setup;
mod ui;

use std::{
    error::Error,
    io,
    time::{Duration, Instant},
};

use app::{App, Screen};
use crossterm::{
    event::{self, Event, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};

fn main() -> Result<(), Box<dyn Error>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout))?;
    let result = run(&mut terminal);
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    result?;
    Ok(())
}

fn run(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> io::Result<()> {
    let mut app = App::default();
    while app.running {
        let started = Instant::now();
        let screen = app.screen;
        let frame_time = if matches!(
            screen,
            Screen::Pong | Screen::DinoDash | Screen::StarSwarm | Screen::ChickenHope
        ) {
            Duration::from_nanos(1_000_000_000 / 144)
        } else {
            Duration::from_nanos(1_000_000_000 / 30)
        };
        app.term = terminal.size()?;
        app.library_cols = ui::library_columns(app.term, app.shown().len());
        app.update();
        terminal.draw(|frame| ui::render(frame, &app))?;

        // Count drawing time against the frame budget and drain input without
        // letting key repeats dictate when the next frame is drawn.
        while event::poll(frame_time.saturating_sub(started.elapsed()))? {
            if let Event::Key(key) = event::read()?
                && key.kind != KeyEventKind::Release
            {
                input::handle_key(&mut app, key.code);
            }
            if !app.running || app.screen != screen || started.elapsed() >= frame_time {
                break;
            }
        }
    }
    Ok(())
}
