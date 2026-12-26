mod app;
mod games;
mod input;
mod setup;
mod ui;

use std::{error::Error, io, time::Duration};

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
        app.term = terminal.size()?;
        app.library_cols = ui::library_columns(app.term, app.shown().len());
        terminal.draw(|frame| ui::render(frame, &app))?;
        // Pong, Dune Dash, Star Swarm and Chicken Hope run at about 60 frames a second so
        // they move smoothly; everything else is fine at 30.
        let frame = if matches!(app.screen, Screen::Pong | Screen::DuneDash | Screen::StarSwarm | Screen::ChickenHope) { 16 } else { 33 };
        if event::poll(Duration::from_millis(frame))?
            && let Event::Key(key) = event::read()?
            && key.kind != KeyEventKind::Release
        {
            input::handle_key(&mut app, key.code);
        }
        app.update();
    }
    Ok(())
}
