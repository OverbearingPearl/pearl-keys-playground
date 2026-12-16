//! pearl-keys-playground --- A terminal to try pearl's plain, vim and emacs
//! keys.
//!
//! The editors own the keys, `pearl-text` owns the buffer, `view` owns the
//! screen, and this file owns the few keys no editor can have: F1 for help,
//! F2 to switch styles, F3 to reset the draft and Ctrl-Q to leave. The
//! terminal lease, the startup probe and the event-driven wait are the
//! family's, shared with pearl-agent through `pearl-terminal`; the loop here
//! draws once per event and parks in the terminal's reader when nothing is
//! happening, so an idle playground costs no frames.

use std::io;

use crossterm::execute;
use pearl_clipboard::SystemClipboard;
use pearl_keys_playground::app::App;
use pearl_keys_playground::cli;
use pearl_keys_playground::keys::{self, Action};
use pearl_keys_playground::terminal;
use pearl_keys_playground::view;
use pearl_terminal::{Enter, Event, Runtime, Screen};
use ratatui::Terminal as RatatuiTerminal;
use ratatui::backend::CrosstermBackend;

fn main() -> io::Result<()> {
    // Answer before the terminal is touched: a version line needs no screen
    // to put back, and raw mode would swallow it.
    if cli::version_requested(std::env::args()) {
        println!("{}", cli::version_line());
        return Ok(());
    }
    // Raw mode is on before the probe: the replies must not be echoed or
    // line-buffered by the tty. The guard hands raw mode, the alternate
    // buffer, paste and the keyboard flags back on every way out.
    let mut screen = Screen::enter(io::stdout(), Enter { mouse: false })?;
    // Probe before the runtime exists: crossterm's reader thread would
    // otherwise eat the replies. The result decides both the key encoding
    // and the advice printed under each banner.
    let info = terminal::probe();
    screen.enhance(info.encoding());
    let mut terminal = RatatuiTerminal::new(CrosstermBackend::new(io::stdout()))?;
    let mut editor = App::with_terminal(info).with_clipboard(std::sync::Arc::new(SystemClipboard));
    let mut runtime = Runtime::new();

    let result = run(&mut terminal, &mut editor, &mut runtime);

    screen.hand_back();
    pearl_terminal::screen::leave_cursor_shape(&mut io::stdout());
    terminal.show_cursor()?;
    result
}

/// The event loop, separated from setup so the screen is always put back.
///
/// One frame per event; between events the thread sleeps in `Runtime::next`.
/// Nothing moves on this screen while no key is pressed, so no tick is asked
/// for and an idle playground draws nothing at all.
fn run(
    terminal: &mut RatatuiTerminal<CrosstermBackend<io::Stdout>>,
    editor: &mut App,
    runtime: &mut Runtime,
) -> io::Result<()> {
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
        match runtime.next()? {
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
