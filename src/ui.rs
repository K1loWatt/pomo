use crate::app::{App, FIELDS, Phase, Screen};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    symbols::Marker,
    text::{Line, Span},
    widgets::{
        Block, BorderType, List, ListItem, ListState, Paragraph,
        canvas::{Canvas, Circle, Line as CLine, Points},
    },
};
use std::f64::consts::TAU;

fn phase_color(p: Phase) -> Color {
    match p {
        Phase::Focus => Color::Red,
        Phase::ShortBreak => Color::Green,
        Phase::LongBreak => Color::Cyan,
    }
}

pub fn draw(f: &mut Frame, app: &App) {
    match app.screen {
        Screen::Timer => draw_timer(f, app),
        Screen::Settings => draw_settings(f, app),
    }
}

fn draw_timer(f: &mut Frame, app: &App) {
    let color = phase_color(app.phase);
    let [header, clock, digits, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(6),
        Constraint::Length(2),
        Constraint::Length(1),
    ])
    .areas(f.area());

    let state = if app.running() { "▶ running" } else { "⏸ paused" };
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(format!(" {} ", app.phase.label()), Style::new().bg(color).fg(Color::Black).bold()),
            Span::raw(format!("  {state}   rounds done: {}", app.rounds_done)),
        ])),
        header,
    );

    draw_clock(f, clock, app.fraction_left(), color);

    let secs = app.remaining().as_secs();
    let mut lines = vec![Line::from(format!("{:02}:{:02}", secs / 60, secs % 60)).bold().fg(color)];
    if let Some(m) = &app.message {
        lines.push(Line::from(m.as_str()).dim());
    }
    f.render_widget(Paragraph::new(lines).alignment(Alignment::Center), digits);

    f.render_widget(
        Paragraph::new(" space start/pause · r reset · n skip · s settings · q quit").dim(),
        footer,
    );
}

/// Simple analog dial: circle, 12 ticks, one hand showing time left
/// (full turn = whole phase), and an arc tracing the remaining part.
fn draw_clock(f: &mut Frame, area: Rect, fraction_left: f64, color: Color) {
    // Terminal cells are ~twice as tall as wide; scale bounds so the circle stays round.
    let w = area.width.max(1) as f64;
    let h = area.height.max(1) as f64 * 2.0;
    let (rx, ry) = if w > h { (1.15 * w / h, 1.15) } else { (1.15, 1.15 * h / w) };

    // Angle measured clockwise from 12 o'clock.
    let point = |frac: f64, r: f64| {
        let a = frac * TAU;
        (r * a.sin(), r * a.cos())
    };

    let arc: Vec<(f64, f64)> = (0..=360)
        .map(|i| i as f64 / 360.0)
        .take_while(|t| *t <= fraction_left)
        .map(|t| point(t, 0.88))
        .collect();

    let canvas = Canvas::default()
        .marker(Marker::Braille)
        .x_bounds([-rx, rx])
        .y_bounds([-ry, ry])
        .paint(move |ctx| {
            ctx.draw(&Circle { x: 0.0, y: 0.0, radius: 1.0, color: Color::Gray });
            for i in 0..12 {
                let (x1, y1) = point(i as f64 / 12.0, 1.0);
                let (x2, y2) = point(i as f64 / 12.0, if i % 3 == 0 { 0.8 } else { 0.9 });
                ctx.draw(&CLine { x1, y1, x2, y2, color: Color::Gray });
            }
            ctx.draw(&Points { coords: &arc, color });
            let (x2, y2) = point(fraction_left, 0.75);
            ctx.draw(&CLine { x1: 0.0, y1: 0.0, x2, y2, color: Color::White });
            ctx.draw(&Circle { x: 0.0, y: 0.0, radius: 0.04, color: Color::White });
        });
    f.render_widget(canvas, area);
}

fn draw_settings(f: &mut Frame, app: &App) {
    let area = centered(f.area(), 52, FIELDS.len() as u16 + 3);
    let [list_area, help] =
        Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).areas(area);

    let items: Vec<ListItem> = FIELDS
        .iter()
        .enumerate()
        .map(|(i, name)| {
            ListItem::new(Line::from(vec![
                Span::raw(format!("{name:<28}")),
                Span::styled(format!("◂ {:>7} ▸", app.field_value(i)), Style::new().bold()),
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(Block::bordered().border_type(BorderType::Rounded).title(" Settings "))
        .highlight_style(Style::new().add_modifier(Modifier::REVERSED))
        .highlight_symbol("› ");
    let mut state = ListState::default().with_selected(Some(app.selected));
    f.render_stateful_widget(list, list_area, &mut state);

    f.render_widget(
        Paragraph::new("↑↓ select · ←→ change · d defaults · esc save").dim().alignment(Alignment::Center),
        help,
    );
}

fn centered(area: Rect, w: u16, h: u16) -> Rect {
    let w = w.min(area.width);
    let h = h.min(area.height);
    Rect::new(area.x + (area.width - w) / 2, area.y + (area.height - h) / 2, w, h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use ratatui::{Terminal, backend::TestBackend};

    fn render(app: &App) -> String {
        let mut t = Terminal::new(TestBackend::new(60, 24)).unwrap();
        t.draw(|f| draw(f, app)).unwrap();
        let buf = t.backend().buffer().clone();
        (0..buf.area.height)
            .map(|y| (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect::<String>() + "\n")
            .collect()
    }

    #[test]
    fn timer_and_settings_render() {
        let mut app = App::new(Config { focus_min: 20, ..Config::default() });
        let timer = render(&app);
        println!("{timer}");
        assert!(timer.contains("20:00") && timer.contains("FOCUS"));
        app.open_settings();
        app.adjust(1);
        let settings = render(&app);
        println!("{settings}");
        assert!(settings.contains("21 min"));
    }
}
