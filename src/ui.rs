use crate::app::{App, FIELDS, Phase, Screen};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    symbols,
    text::{Line, Span},
    widgets::{Block, BorderType, LineGauge, List, ListItem, ListState, Paragraph},
};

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
    let [header, body, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(5),
        Constraint::Length(1),
    ])
    .areas(f.area());

    let state = if app.running() {
        "▶ running"
    } else {
        "⏸ paused"
    };
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(
                format!(" {} ", app.phase.label()),
                Style::new().bg(color).fg(Color::Black).bold(),
            ),
            Span::raw(format!("  {state}   rounds done: {}", app.rounds_done)),
        ])),
        header,
    );

    let secs = app.remaining().as_secs();
    let text = format!("{:02}:{:02}", secs / 60, secs % 60);
    let digits = big_text(&text, body.width, body.height.saturating_sub(4));
    let digit_h = digits.len() as u16;

    // Digits, then a progress bar and status line, centered vertically as one block.
    let block_h = digit_h + 4;
    let top = body.y + body.height.saturating_sub(block_h) / 2;
    let digits_area = Rect::new(body.x, top, body.width, digit_h);
    let bar_w = body.width.min(60).saturating_sub(4);
    let bar_area = Rect::new(
        body.x + (body.width - bar_w) / 2,
        top + digit_h + 1,
        bar_w,
        1,
    );
    let msg_area = Rect::new(body.x, top + digit_h + 3, body.width, 1).intersection(body);

    f.render_widget(
        Paragraph::new(digits.into_iter().map(Line::from).collect::<Vec<_>>())
            .style(Style::new().fg(color).bold())
            .alignment(Alignment::Center),
        digits_area.intersection(body),
    );
    f.render_widget(
        LineGauge::default()
            .ratio(app.fraction_left())
            .label("")
            .filled_style(Style::new().fg(color))
            .unfilled_style(Style::new().fg(Color::DarkGray))
            .line_set(symbols::line::THICK),
        bar_area.intersection(body),
    );
    if let Some(m) = &app.message {
        f.render_widget(
            Paragraph::new(m.as_str())
                .dim()
                .alignment(Alignment::Center),
            msg_area,
        );
    }

    f.render_widget(
        Paragraph::new(" space start/pause · r reset · n skip · s settings · q quit").dim(),
        footer,
    );
}

/// 5x5 block glyphs for digits and ':'.
fn glyph(c: char) -> [&'static str; 5] {
    match c {
        '0' => ["#####", "#   #", "#   #", "#   #", "#####"],
        '1' => ["  ## ", "   # ", "   # ", "   # ", "  ###"],
        '2' => ["#####", "    #", "#####", "#    ", "#####"],
        '3' => ["#####", "    #", "#####", "    #", "#####"],
        '4' => ["#   #", "#   #", "#####", "    #", "    #"],
        '5' => ["#####", "#    ", "#####", "    #", "#####"],
        '6' => ["#####", "#    ", "#####", "#   #", "#####"],
        '7' => ["#####", "    #", "    #", "    #", "    #"],
        '8' => ["#####", "#   #", "#####", "#   #", "#####"],
        '9' => ["#####", "#   #", "#####", "    #", "#####"],
        _ => [" ", "#", " ", "#", " "],
    }
}

/// Render `text` as big block letters, scaled as large as fits in `w` x `h`.
/// Falls back to plain text when the terminal is too small.
fn big_text(text: &str, w: u16, h: u16) -> Vec<String> {
    let glyphs: Vec<_> = text.chars().map(glyph).collect();
    // Width in pixels: glyph widths + 1px gap between glyphs; each pixel is 2 cells wide.
    let px_w: usize = glyphs.iter().map(|g| g[0].len()).sum::<usize>() + glyphs.len() - 1;
    let scale = (w as usize / (px_w * 2)).min(h as usize / 5);
    if scale == 0 {
        return vec![text.to_string()];
    }
    let mut rows = Vec::new();
    for r in 0..5 {
        let line: String = glyphs
            .iter()
            .map(|g| {
                g[r].chars()
                    .map(|c| if c == '#' { "█" } else { " " }.repeat(scale * 2))
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join(&" ".repeat(scale * 2));
        rows.extend(std::iter::repeat_n(line, scale));
    }
    rows
}

fn draw_settings(f: &mut Frame, app: &App) {
    let area = centered(f.area(), 62, FIELDS.len() as u16 + 3);
    let [list_area, help] =
        Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).areas(area);

    let items: Vec<ListItem> = FIELDS
        .iter()
        .enumerate()
        .map(|(i, name)| {
            ListItem::new(Line::from(vec![
                Span::raw(format!("{name:<28}")),
                Span::styled(
                    format!("◂ {:>7} ▸", app.field_value(i)),
                    Style::new().bold(),
                ),
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::bordered()
                .border_type(BorderType::Rounded)
                .title(" Settings "),
        )
        .highlight_style(Style::new().add_modifier(Modifier::REVERSED))
        .highlight_symbol("› ");
    let mut state = ListState::default().with_selected(Some(app.selected));
    f.render_stateful_widget(list, list_area, &mut state);

    f.render_widget(
        Paragraph::new("↑↓ select · ←→ change · t test alert · d defaults · esc save")
            .dim()
            .alignment(Alignment::Center),
        help,
    );
}

fn centered(area: Rect, w: u16, h: u16) -> Rect {
    let w = w.min(area.width);
    let h = h.min(area.height);
    Rect::new(
        area.x + (area.width - w) / 2,
        area.y + (area.height - h) / 2,
        w,
        h,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use ratatui::{Terminal, backend::TestBackend};

    fn render(app: &App) -> String {
        let mut t = Terminal::new(TestBackend::new(70, 20)).unwrap();
        t.draw(|f| draw(f, app)).unwrap();
        let buf = t.backend().buffer().clone();
        (0..buf.area.height)
            .map(|y| {
                (0..buf.area.width)
                    .map(|x| buf[(x, y)].symbol())
                    .collect::<String>()
                    + "\n"
            })
            .collect()
    }

    #[test]
    fn timer_and_settings_render() {
        let mut app = App::new(Config {
            focus_min: 20,
            ..Config::default()
        });
        let timer = render(&app);
        println!("{timer}");
        assert!(timer.contains("FOCUS") && timer.contains("██████████  ██████████      ██████████"));
        assert_eq!(big_text("20:00", 20, 3), vec!["20:00"]);
        app.open_settings();
        app.adjust(1);
        let settings = render(&app);
        println!("{settings}");
        assert!(settings.contains("21 min"));
    }
}
