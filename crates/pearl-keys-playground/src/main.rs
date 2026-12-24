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

use crossterm::cursor::SetCursorStyle;
use crossterm::event::KeyEvent;
use pearl_clipboard::SystemClipboard;
use pearl_keys_playground::app::App;
use pearl_keys_playground::cli;
use pearl_keys_playground::keys::{self, Action};
use pearl_keys_playground::terminal::{Support, Terminal};
use pearl_keys_playground::view;
use pearl_tui::{Host, RunConfig};

fn main() -> io::Result<()> {
    // Answer before the terminal is touched: a version line needs no screen
    // to put back, and raw mode would swallow it.
    if cli::version_requested(std::env::args()) {
        println!("{}", cli::version_line());
        return Ok(());
    }
    // The host loop probes before borrowing the terminal and hands the
    // result to `Host::terminal`; the optional simulated tier overrides the
    // display only, so any machine can show all three.
    let mut screen_app = Playground::new(cli::requested_tier(std::env::args()));
    pearl_tui::run(&mut screen_app, RunConfig { mouse: false })
}

/// The playground as the generic host loop sees it: a frame, a decoded key,
/// and a terminal hold between frames.
struct Playground {
    editor: App,
    quit: bool,
    clean: bool,
}

impl Playground {
    fn new(tier: Option<Support>) -> Self {
        let mut editor = App::with_terminal(Terminal::unknown())
            .with_clipboard(std::sync::Arc::new(SystemClipboard));
        if let Some(tier) = tier {
            editor.simulate(Some(tier));
        }
        Self {
            editor,
            quit: false,
            clean: false,
        }
    }
}

impl Host for Playground {
    fn draw(&mut self, frame: &mut ratatui::Frame) {
        view::draw(frame.area(), frame, &mut self.editor);
    }

    fn key(&mut self, event: KeyEvent) {
        match keys::decode(event) {
            Some(Action::Quit) => {
                self.quit = true;
            }
            Some(Action::Help) => {
                self.editor.toggle_help();
            }
            Some(Action::Style) => {
                self.editor.toggle_style();
                self.clean = true;
            }
            Some(Action::Reset) => {
                self.editor.reset();
                self.clean = true;
            }
            Some(Action::Tier) => {
                self.editor.cycle_simulated_support();
                self.clean = true;
            }
            Some(Action::Notice) => {
                self.editor.toggle_notice();
                self.clean = true;
            }
            Some(Action::PageUp) => {
                self.editor.page_up();
            }
            Some(Action::PageDown) => {
                self.editor.page_down();
            }
            Some(Action::Edit(key)) => {
                self.editor.press(key);
            }
            None => {}
        }
    }

    fn paste(&mut self, text: String) {
        self.editor.paste(&text);
    }

    fn resized(&mut self, columns: u16, _rows: u16) {
        self.editor.set_draft_width(columns as usize);
    }

    fn caret(&self) -> Option<SetCursorStyle> {
        // The help page places no cursor, so none is shown there.
        (!self.editor.help()).then(|| view::cursor_style(self.editor.caret_shape()))
    }

    fn redraw(&mut self) -> bool {
        std::mem::take(&mut self.clean)
    }

    fn quitting(&self) -> bool {
        self.quit
    }

    fn terminal(&mut self, info: &Terminal) {
        self.editor.set_terminal(info);
    }

    fn enhanced(&mut self, capable: bool) {
        self.editor.set_enhanced(capable);
    }
}
