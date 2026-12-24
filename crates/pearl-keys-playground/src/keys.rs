//! keys --- The terminal's keys, translated for the editors and the host.
//!
//! `crossterm` reports a key as a code and a set of modifiers; `pearl-text`
//! asks for a `Key` whose shift has already been folded into a character.
//! The host keeps six keys for itself -- quit, help, style, reset, tier and
//! notice -- so they never reach an editor. Everything else goes to the live
//! style.

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use pearl_text::{Code, Key};

/// A key the host answers before an editor sees it, or one for an editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Ctrl-Q: leave the playground.
    Quit,
    /// F1: show or hide the key list.
    Help,
    /// F2: change which editor answers keys.
    Style,
    /// F3: put the sample draft back.
    Reset,
    /// F4: simulate the next terminal support tier.
    Tier,
    /// F5: show or hide the legacy startup notice.
    Notice,
    /// PageUp: read a page back in the host's view of the draft.
    PageUp,
    /// PageDown: read a page forward in the host's view of the draft.
    PageDown,
    /// A key for the live editor.
    Edit(Key),
}

/// Translate one terminal event. Super, Hyper and Meta chords belong to the
/// window manager, not to a sentence, so they are dropped here.
pub fn decode(event: KeyEvent) -> Option<Action> {
    // With REPORT_EVENT_TYPES on, one tap produces a Press and a Release.
    // Counting both would type every character twice. Repeat is a held key
    // and must still reach the editor; Release never changes the draft.
    if event.kind == KeyEventKind::Release {
        return None;
    }

    if event
        .modifiers
        .intersects(KeyModifiers::SUPER | KeyModifiers::HYPER | KeyModifiers::META)
    {
        return None;
    }

    let ctrl = event.modifiers.contains(KeyModifiers::CONTROL);
    let alt = event.modifiers.contains(KeyModifiers::ALT);

    if ctrl && !alt {
        match event.code {
            KeyCode::Char('q') => return Some(Action::Quit),
            _ => {}
        }
    }
    match event.code {
        KeyCode::F(1) => return Some(Action::Help),
        KeyCode::F(2) => return Some(Action::Style),
        KeyCode::F(3) => return Some(Action::Reset),
        KeyCode::F(4) => return Some(Action::Tier),
        KeyCode::F(5) => return Some(Action::Notice),
        _ => {}
    }

    // The editors' `Code` has no page keys: a page belongs to a screen.
    // Plain terminals send these two, so the host keeps them for the view.
    if !ctrl && !alt {
        match event.code {
            KeyCode::PageUp => return Some(Action::PageUp),
            KeyCode::PageDown => return Some(Action::PageDown),
            _ => {}
        }
    }

    let code = match event.code {
        KeyCode::Char(c) => Code::Char(c),
        KeyCode::Backspace => Code::Backspace,
        KeyCode::Delete => Code::Delete,
        KeyCode::Left => Code::Left,
        KeyCode::Right => Code::Right,
        KeyCode::Up => Code::Up,
        KeyCode::Down => Code::Down,
        KeyCode::Home => Code::Home,
        KeyCode::End => Code::End,
        KeyCode::Enter => Code::Enter,
        KeyCode::Tab => Code::Tab,
        KeyCode::Esc => Code::Escape,
        _ => Code::Other,
    };

    // A letter carries its own shift. Shift on a special key changes which
    // key it is -- shift-enter is a line break, not a submit.
    let shift =
        !matches!(event.code, KeyCode::Char(_)) && event.modifiers.contains(KeyModifiers::SHIFT);
    let mut key = Key::new(code);
    if shift {
        key = key.shift();
    }
    if ctrl {
        key = key.ctrl();
    }
    if alt {
        key = key.alt();
    }
    Some(Action::Edit(key))
}
