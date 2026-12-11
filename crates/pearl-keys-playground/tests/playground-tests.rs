//! playground-tests --- Stories for the host around the two editors.
//!
//! The editors' own stories live in their crates. These ones are about the
//! playground: that a key reaches the live style, that switching styles
//! keeps the words, that host keys stay out of the draft, and that the
//! screen can see the caret and the query.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use pearl_gwt::gwt;
use pearl_keys_playground::app::{App, Style};
use pearl_keys_playground::keys::{Action, decode};
use pearl_keys_playground::view;
use pearl_text::{Code, Key, Outcome};

/// Press a character in the live style.
fn type_key(editor: &mut App, c: char) -> Outcome {
    editor.press(Key::ch(c))
}

gwt! {
    given "a playground that starts in vim"
    when "the first key is asked for"
    then "vim is the live style and its help names modes" {
        let editor = App::new();
        assert_eq!(editor.style(), Style::Vim);
        assert!(editor.keys().iter().any(|(keys, _)| keys.contains("i|a|I|A")));
    }
}

gwt! {
    given "vim's insert mode"
    when "a sentence is typed"
    then "the words land in the shared buffer" {
        let mut editor = App::new();
        for c in "hello world".chars() {
            type_key(&mut editor, c);
        }
        assert!(editor.buffer().text().contains("hello world"));
    }
}

gwt! {
    given "a draft with words in it"
    when "F2 switches to emacs"
    then "the words stay and emacs answers the next key" {
        let mut editor = App::new();
        editor.toggle_style();
        assert_eq!(editor.style(), Style::Emacs);
        assert!(editor.buffer().text().contains("editor is a set of keys"));
        let before = editor.buffer().caret();
        editor.press(Key::new(Code::Left));
        assert_eq!(editor.buffer().caret(), before.saturating_sub(1));
    }
}

gwt! {
    given "a vim search with letters typed"
    when "the status line is drawn"
    then "the query and its prompt are named" {
        let mut editor = App::new();
        editor.press(Key::escape());
        type_key(&mut editor, '/');
        for c in "shape".chars() {
            type_key(&mut editor, c);
        }
        let status = editor.status();
        assert!(status.contains('/'), "{status}");
        assert!(status.contains("shape"), "{status}");
    }
}

gwt! {
    given "a key that belongs to the host"
    when "ctrl-q is decoded"
    then "the request to quit does not reach an editor" {
        let event = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL);
        assert_eq!(decode(event), Some(Action::Quit));
    }
}

gwt! {
    given "a function key"
    when "F1 and F2 are decoded"
    then "they ask for help and for a style change" {
        assert_eq!(decode(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)), Some(Action::Help));
        assert_eq!(decode(KeyEvent::new(KeyCode::F(2), KeyModifiers::NONE)), Some(Action::Style));
    }
}

gwt! {
    given "a plain letter and a control chord"
    when "they are decoded"
    then "the editors receive a key with the right code and modifier" {
        let plain = decode(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE));
        assert_eq!(plain, Some(Action::Edit(Key::ch('a'))));
        let control = decode(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL));
        assert_eq!(control, Some(Action::Edit(Key::ch('f').ctrl())));
    }
}

gwt! {
    given "a window-manager chord"
    when "it is decoded"
    then "no editor receives it" {
        let event = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::SUPER);
        assert_eq!(decode(event), None);
    }
}

gwt! {
    given "a caret in the middle of a word"
    when "the buffer is drawn as lines"
    then "the caret is a reversed span and the rest is plain" {
        let mut buffer = pearl_text::Buffer::new("abc");
        buffer.set_caret(1);
        let lines = view::lines(&buffer);
        assert_eq!(lines.len(), 1);
        let spans = &lines[0].spans;
        assert_eq!(spans.len(), 3);
        assert_eq!(spans[1].content, "b");
        assert!(spans[1].style.add_modifier.contains(ratatui::style::Modifier::REVERSED));
    }
}

gwt! {
    given "a caret past the last character"
    when "the buffer is drawn as lines"
    then "there is still a reversed span to see" {
        let buffer = pearl_text::Buffer::new("ab");
        let lines = view::lines(&buffer);
        let spans = &lines[0].spans;
        assert_eq!(spans.len(), 3);
        assert_eq!(spans[2].content, " ");
    }
}
