mod app;
mod config;
mod notify;
mod ui;

use app::{App, FIELDS, Screen};
use config::Config;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use std::time::Duration;

fn main() -> std::io::Result<()> {
    if std::env::args().any(|a| a == "--version" || a == "-V") {
        println!("pomodoro {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    let mut terminal = ratatui::init();
    let mut app = App::new(Config::load());

    let result = (|| -> std::io::Result<()> {
        while !app.quit {
            app.tick();
            if let Some((finished, next)) = app.take_done() {
                notify::phase_done(finished, next, app.config.notification, app.config.sound);
            }
            terminal.draw(|f| ui::draw(f, &app))?;

            if event::poll(Duration::from_millis(200))? {
                if let Event::Key(k) = event::read()? {
                    if k.kind == KeyEventKind::Press {
                        handle_key(&mut app, k.code);
                    }
                }
            }
        }
        Ok(())
    })();

    ratatui::restore();
    result
}

fn handle_key(app: &mut App, key: KeyCode) {
    match app.screen {
        Screen::Timer => match key {
            KeyCode::Char('q') | KeyCode::Esc => app.quit = true,
            KeyCode::Char(' ') => app.toggle(),
            KeyCode::Char('r') => app.reset(),
            KeyCode::Char('n') => app.skip(),
            KeyCode::Char('s') => app.open_settings(),
            _ => {}
        },
        Screen::Settings => match key {
            KeyCode::Esc | KeyCode::Char('s') | KeyCode::Char('q') | KeyCode::Enter => {
                app.close_settings()
            }
            KeyCode::Up | KeyCode::Char('k') => {
                app.selected = (app.selected + FIELDS.len() - 1) % FIELDS.len()
            }
            KeyCode::Down | KeyCode::Char('j') => app.selected = (app.selected + 1) % FIELDS.len(),
            KeyCode::Left | KeyCode::Char('h') | KeyCode::Char('-') => app.adjust(-1),
            KeyCode::Right | KeyCode::Char('l') | KeyCode::Char('+') => app.adjust(1),
            KeyCode::Char('d') => app.config = Config::default(),
            KeyCode::Char('t') => notify::phase_done(
                app::Phase::Focus,
                app::Phase::ShortBreak,
                app.config.notification,
                app.config.sound,
            ),
            _ => {}
        },
    }
}
