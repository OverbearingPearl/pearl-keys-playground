//! pearl-keys-playground --- A terminal to try pearl's plain, vim and emacs
//! keys.
//!
//! The editors own the keys, `pearl-text` owns the buffer, and this file owns
//! the screen and the few keys no editor can have: F1 for help, F2 to switch
//! styles, F3 to reset the draft and Ctrl-Q to leave. The terminal is probed
//! before the event loop starts, and the answer decides both the key
//! encoding and the advice printed under each banner.

use std::io::{self, stdout};
use std::time::Duration;

use crossterm::event::{
    self, Event, KeyboardEnhancementFlags, PopKeyboardEnhancementFlags,
    PushKeyboardEnhancementFlags,
};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use keys::Action;
use pearl_keys_playground::app::App;
use pearl_keys_playground::keys;
use pearl_keys_playground::terminal;
use pearl_keys_playground::view;
use pearl_text::Encoding;
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style as UiStyle};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut out = stdout();
    execute!(out, EnterAlternateScreen)?;
    // Probe before the first event poll: crossterm's reader thread would
    // otherwise eat the replies. The result decides both the key encoding
    // and the advice printed under each banner.
    let info = terminal::probe();
    let enhanced = info.encoding() == Encoding::Enhanced;
    if enhanced {
        execute!(
            out,
            PushKeyboardEnhancementFlags(
                KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
                    | KeyboardEnhancementFlags::REPORT_EVENT_TYPES
                    | KeyboardEnhancementFlags::REPORT_ALTERNATE_KEYS
            )
        )?;
    }
    let mut screen = Terminal::new(CrosstermBackend::new(out))?;
    let mut editor = App::with_terminal(info);

    let result = run(&mut screen, &mut editor);

    disable_raw_mode()?;
    if enhanced {
        execute!(screen.backend_mut(), PopKeyboardEnhancementFlags)?;
    }
    execute!(screen.backend_mut(), LeaveAlternateScreen)?;
    screen.show_cursor()?;
    result
}

/// The event loop, separated from setup so the screen is always put back.
fn run(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>, editor: &mut App) -> io::Result<()> {
    loop {
        terminal.draw(|frame| draw(frame.area(), frame, editor))?;
        if !event::poll(Duration::from_millis(50))? {
            continue;
        }
        if let Event::Key(event) = event::read()? {
            match keys::decode(event) {
                Some(Action::Quit) => return Ok(()),
                Some(Action::Help) => editor.toggle_help(),
                Some(Action::Style) => {
                    editor.toggle_style();
                    terminal.clear()?;
                }
                Some(Action::Reset) => {
                    editor.reset();
                    terminal.clear()?;
                }
                Some(Action::Edit(key)) => {
                    editor.press(key);
                }
                None => {}
            }
        }
    }
}

/// Draw the draft, the status line and the help page.
fn draw(area: Rect, frame: &mut ratatui::Frame, editor: &App) {
    let [top, middle, bottom] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(3),
        Constraint::Length(1),
    ])
    .areas(area);

    let style = editor.style().name();
    let header = Line::from(vec![
        Span::styled(
            " pearl-keys-playground ",
            UiStyle::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(format!(
            "— {style} · F1 help · F2 style · F3 reset · Ctrl-Q quit"
        )),
    ]);
    frame.render_widget(Paragraph::new(header), top);

    let title = format!(" {style} ");
    let draft = Paragraph::new(view::lines_with_advice(
        editor.buffer(),
        editor.banner_rows(),
        &editor.advice(),
        view::banner_tint(editor.style()),
    ))
    .wrap(Wrap { trim: false })
    .block(Block::default().borders(Borders::ALL).title(title));
    frame.render_widget(draft, middle);

    let notice = editor.notice().map(String::from).unwrap_or_default();
    let footer = Line::from(vec![
        Span::styled(editor.status(), UiStyle::default().fg(Color::Yellow)),
        Span::raw(format!("  {notice}")),
    ]);
    frame.render_widget(Paragraph::new(footer), bottom);

    if editor.help() {
        draw_help(area, frame, editor);
    }
}

/// Draw the key list over the draft. It is a page, not a prompt: keys still
/// go to the editor, and F1 closes it again.
fn draw_help(area: Rect, frame: &mut ratatui::Frame, editor: &App) {
    let inner = Rect {
        x: area.x + 2,
        y: area.y + 2,
        width: area.width.saturating_sub(4),
        height: area.height.saturating_sub(4),
    };
    frame.render_widget(Clear, inner);
    let rows = editor.keys();
    let lines: Vec<Line<'static>> = rows
        .into_iter()
        .map(|(keys, meaning)| {
            Line::from(vec![
                Span::styled(format!(" {keys:<24}"), UiStyle::default().fg(Color::Green)),
                Span::raw(meaning.to_string()),
            ])
        })
        .collect();
    let page = Paragraph::new(lines).wrap(Wrap { trim: false }).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" keys ")
            .border_style(UiStyle::default().fg(Color::Cyan)),
    );
    frame.render_widget(page, inner);
}
