//! pearl-keys-playground --- A terminal to try pearl's plain, vim and emacs
//! keys.
//!
//! The editors own the keys, `pearl-text` owns the buffer, `view` owns the
//! screen, and this file owns the few keys no editor can have: F1 for help,
//! F2 to switch styles, F3 to reset the draft and Ctrl-Q to leave. The
//! terminal is probed before the event loop starts, and the answer decides
//! both the key encoding and the advice printed below the editing box.

use std::io::{self, stdout};
use std::time::Duration;

use crossterm::cursor::SetCursorStyle;
use crossterm::event::{
    self, DisableBracketedPaste, EnableBracketedPaste, Event, KeyboardEnhancementFlags,
    PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use keys::Action;
use pearl_clipboard::SystemClipboard;
use pearl_keys_playground::app::App;
use pearl_keys_playground::cli;
use pearl_keys_playground::keys;
use pearl_keys_playground::terminal;
use pearl_keys_playground::view;
use pearl_text::Encoding;
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;

fn main() -> io::Result<()> {
    // Answer before the terminal is touched: a version line needs no screen
    // to put back, and raw mode would swallow it.
    if cli::version_requested(std::env::args()) {
        println!("{}", cli::version_line());
        return Ok(());
    }
    enable_raw_mode()?;
    let mut out = stdout();
    execute!(out, EnterAlternateScreen, EnableBracketedPaste)?;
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
    let mut editor = App::with_terminal(info).with_clipboard(std::sync::Arc::new(SystemClipboard));

    let result = run(&mut screen, &mut editor);

    disable_raw_mode()?;
    if enhanced {
        execute!(screen.backend_mut(), PopKeyboardEnhancementFlags)?;
    }
    execute!(
        screen.backend_mut(),
        DisableBracketedPaste,
        SetCursorStyle::DefaultUserShape,
        LeaveAlternateScreen
    )?;
    screen.show_cursor()?;
    result
}

/// The event loop, separated from setup so the screen is always put back.
fn run(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>, editor: &mut App) -> io::Result<()> {
    loop {
        terminal.draw(|frame| view::draw(frame.area(), frame, editor))?;
        // The frame placed a real cursor on the caret and left the fake
        // reversed cell unpainted. Ask the terminal for the shape the live
        // editor named; a hand in Normal sees a block, one writing sees a
        // bar. The help page places no cursor, so none is shown there.
        if editor.help() {
            terminal.hide_cursor()?;
        } else {
            terminal.show_cursor()?;
            execute!(
                terminal.backend_mut(),
                view::cursor_style(editor.caret_shape())
            )?;
        }
        if !event::poll(Duration::from_millis(50))? {
            continue;
        }
        match event::read()? {
            Event::Key(event) => match keys::decode(event) {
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
                Some(Action::PageUp) => editor.page_up(),
                Some(Action::PageDown) => editor.page_down(),
                Some(Action::Edit(key)) => {
                    editor.press(key);
                }
                None => {}
            },
            // A paste is text, not a burst of keys. The terminal owns the
            // selection and sends it whole once bracketed paste is on.
            Event::Paste(text) => editor.paste(&text),
            // The glass changed size. Report it before a key can arrive, so a
            // reflow folds to the width on screen and not the one that left.
            Event::Resize(columns, _) => editor.set_draft_width(columns as usize),
            _ => {}
        }
    }
}
