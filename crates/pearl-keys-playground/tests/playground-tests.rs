//! playground-tests --- Stories for the host around the three editors.
//!
//! The editors' own stories live in their crates. These ones are about the
//! playground: that a key reaches the live style, that switching styles
//! clears the draft and puts a new banner under the caret, that host keys
//! stay out of the draft, and that the screen can see the caret and a query.

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use pearl_gwt::gwt;
use pearl_keys_playground::app::{App, Style};
use pearl_keys_playground::keys::{Action, decode};
use pearl_keys_playground::terminal::{self, Terminal};
use pearl_keys_playground::view;
use pearl_text::{Code, Encoding, Key, Outcome};

/// Press a character in the live style.
fn type_key(editor: &mut App, c: char) -> Outcome {
    editor.press(Key::ch(c))
}

gwt! {
    given "a playground that starts plain"
    when "the first key is asked for"
    then "plain is the live style and its help names the arrow keys" {
        let editor = App::new();
        assert_eq!(editor.style(), Style::Plain);
        assert!(editor.keys().iter().any(|(keys, _)| keys.contains('\u{21e6}')));
    }
}

gwt! {
    given "a plain field under its banner"
    when "a sentence is typed"
    then "the words land on the caret's blank line" {
        let mut editor = App::new();
        for c in "hello world".chars() {
            type_key(&mut editor, c);
        }
        assert!(editor.buffer().text().contains("hello world"));
        assert!(editor.buffer().text().starts_with(Style::Plain.banner()));
    }
}

gwt! {
    given "a plain field"
    when "the left arrow is pressed"
    then "the caret walks back one character" {
        let mut editor = App::new();
        for c in "hi".chars() {
            type_key(&mut editor, c);
        }
        let before = editor.buffer().caret();
        editor.press(Key::new(Code::Left));
        assert_eq!(editor.buffer().caret(), before - 1);
    }
}

gwt! {
    given "a draft with words in it"
    when "F2 walks to vim and then to emacs"
    then "each switch clears the words and draws its own banner" {
        let mut editor = App::new();
        for c in "typed words".chars() {
            type_key(&mut editor, c);
        }
        editor.toggle_style();
        assert_eq!(editor.style(), Style::Vim);
        assert!(editor.buffer().text().starts_with(Style::Vim.banner()));
        assert!(!editor.buffer().text().contains("typed words"));
        editor.toggle_style();
        assert_eq!(editor.style(), Style::Emacs);
        assert!(editor.buffer().text().starts_with(Style::Emacs.banner()));
    }
}

gwt! {
    given "emacs is live"
    when "F2 walks back to plain"
    then "the cycle closes and the plain banner returns" {
        let mut editor = App::new();
        editor.toggle_style();
        editor.toggle_style();
        editor.toggle_style();
        assert_eq!(editor.style(), Style::Plain);
        assert!(editor.buffer().text().starts_with(Style::Plain.banner()));
    }
}

gwt! {
    given "a style has just been switched"
    when "the caret's row is found"
    then "it sits on the blank line directly under the banner" {
        let mut editor = App::new();
        editor.toggle_style();
        let logo = Style::Vim.banner();
        let blank = logo.chars().count() + 1;
        assert_eq!(editor.buffer().caret(), blank);
        let text = editor.buffer().text();
        let chars: Vec<char> = text.chars().collect();
        assert_eq!(chars[blank], '\n');
        assert_eq!(chars[blank - 1], '\n');
    }
}

gwt! {
    given "vim is live"
    when "Escape and a search are typed"
    then "the status line names the query and its prompt" {
        let mut editor = App::new();
        editor.toggle_style();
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
        assert_eq!(
            decode(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)),
            Some(Action::Help)
        );
        assert_eq!(
            decode(KeyEvent::new(KeyCode::F(2), KeyModifiers::NONE)),
            Some(Action::Style)
        );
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
    given "a terminal that reports press and release separately"
    when "one tap sends a press, a repeat and a release"
    then "only the press and repeat change the draft" {
        let mut press = KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE);
        press.kind = KeyEventKind::Press;
        let mut repeat = KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE);
        repeat.kind = KeyEventKind::Repeat;
        let mut release = KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE);
        release.kind = KeyEventKind::Release;

        assert_eq!(decode(press), Some(Action::Edit(Key::ch('x'))));
        assert_eq!(decode(repeat), Some(Action::Edit(Key::ch('x'))));
        assert_eq!(decode(release), None);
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
        assert!(spans[1]
            .style
            .add_modifier
            .contains(ratatui::style::Modifier::REVERSED));
    }
}

gwt! {
    given "a caret on an empty line under a banner"
    when "the buffer is drawn as lines"
    then "a reversed space marks the line and the banner is untouched" {
        let editor = App::new();
        let lines = view::lines(editor.buffer());
        let logo_lines = Style::Plain.banner().lines().count();
        assert_eq!(lines.len() > logo_lines + 1, true);
        let blank = &lines[logo_lines];
        assert_eq!(blank.spans.len(), 1);
        assert_eq!(blank.spans[0].content, " ");
        assert!(blank.spans[0]
            .style
            .add_modifier
            .contains(ratatui::style::Modifier::REVERSED));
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

gwt! {
    given "a terminal that answers XTVERSION and the keyboard query"
    when "its replies are parsed"
    then "it is named and its encoding is enhanced" {
        let name = terminal::parse_name(b"\x1bP>|ghostty 1.3.1\x1b\\");
        assert_eq!(name.as_deref(), Some("Ghostty"));
        assert!(terminal::parse_keyboard_flags(b"\x1b[?u\x1b[?62;22c"));
    }
}

gwt! {
    given "a silent terminal in macOS Terminal.app"
    when "the environment is used as the fallback"
    then "it is still named but stays on the plain encoding" {
        let info = Terminal::new("Terminal.app", Encoding::Plain);
        assert_eq!(info.name(), "Terminal.app");
        assert_eq!(info.encoding(), Encoding::Plain);
    }
}

gwt! {
    given "Terminal.app with emacs live"
    when "the advice under the banner is read"
    then "it names the Option chord and the raw-mode exception" {
        let mut editor = App::with_terminal(Terminal::new("Terminal.app", Encoding::Plain));
        editor.toggle_style();
        editor.toggle_style();
        assert_eq!(editor.style(), Style::Emacs);
        let advice = editor.advice().join("\n");
        assert!(advice.contains("M-f / M-b / M-d"), "{advice}");
        assert!(advice.contains("Use Option as Meta key"), "{advice}");
        assert!(advice.contains("C-s / C-r"), "{advice}");
        assert!(advice.contains("C-Space"), "{advice}");
    }
}

gwt! {
    given "Ghostty with the keyboard protocol answered"
    when "the style is switched twice"
    then "every style reports that its keys arrive intact" {
        let mut editor = App::with_terminal(Terminal::new("Ghostty", Encoding::Enhanced));
        assert!(editor.advice().join("\n").contains("every style key"));
        editor.toggle_style();
        assert!(editor.advice().join("\n").contains("every style key"));
        editor.toggle_style();
        assert!(editor.advice().join("\n").contains("every style key"));
    }
}

gwt! {
    given "a terminal with plain keys"
    when "F2 walks from plain to vim to emacs"
    then "the advice changes with the live style" {
        let mut editor = App::with_terminal(Terminal::new("Terminal.app", Encoding::Plain));
        let plain = editor.advice().join("\n");
        editor.toggle_style();
        let vim = editor.advice().join("\n");
        editor.toggle_style();
        let emacs = editor.advice().join("\n");
        assert!(!plain.contains("C-s / C-r"));
        assert!(!vim.contains("C-s / C-r"));
        assert!(emacs.contains("C-s / C-r"));
    }
}

gwt! {
    given "advice on the screen"
    when "the buffer is drawn with it"
    then "it sits below the caret row and the draft is unchanged" {
        let editor = App::new();
        let advice = vec![String::from(" header"), String::from("  a note")];
        let text = editor.buffer().text().to_string();
        let rows = view::lines_with_advice(
            editor.buffer(),
            editor.banner_rows(),
            &advice,
            view::banner_tint(editor.style()),
        );
        let caret_row = editor.banner_rows();
        assert_eq!(rows[caret_row].spans[0].content, " ");
        assert_eq!(rows[caret_row + 1].spans[0].content, " header");
        assert_eq!(rows[caret_row + 2].spans[0].content, "  a note");
        assert_eq!(editor.buffer().text(), text);
    }
}

gwt! {
    given "the three styles"
    when "their banners are drawn"
    then "each gets one quiet tint and the typed words stay uncoloured" {
        use ratatui::style::Color;

        assert_eq!(view::banner_tint(Style::Plain), Color::Gray);
        assert_eq!(view::banner_tint(Style::Vim), Color::Green);
        assert_eq!(view::banner_tint(Style::Emacs), Color::Cyan);

        let editor = App::new();
        let rows = view::lines_with_advice(
            editor.buffer(),
            editor.banner_rows(),
            &[],
            view::banner_tint(editor.style()),
        );
        // The banner rows carry the tint; the draft and caret row do not.
        assert_eq!(rows[0].spans[0].style.fg, Some(Color::Gray));
        assert_eq!(rows[editor.banner_rows() - 1].spans[0].style.fg, Some(Color::Gray));
        assert_eq!(rows[editor.banner_rows() + 1].spans[0].style.fg, None);
    }
}

gwt! {
    given "a fresh playground in each style"
    when "plain letters are typed without a prefix key"
    then "all three insert the text and echo it on the caret's new line" {
        for style in [0, 1, 2] {
            let mut editor = App::new();
            for _ in 0..style {
                editor.toggle_style();
            }
            let caret = editor.buffer().caret();
            for c in "abc".chars() {
                type_key(&mut editor, c);
            }
            assert!(
                editor.buffer().text().contains("abc"),
                "style {style} did not echo plain typing"
            );
            assert_eq!(editor.buffer().caret(), caret + 3);
        }
    }
}

gwt! {
    given "the caret after a style switch"
    when "the buffer's characters are read"
    then "the caret sits on the empty line directly under the banner" {
        for style in [0, 1, 2] {
            let mut editor = App::new();
            for _ in 0..style {
                editor.toggle_style();
            }
            let logo = editor.style().banner();
            let caret = editor.buffer().caret();
            let chars: Vec<char> = editor.buffer().text().chars().collect();
            assert_eq!(caret, logo.chars().count() + 1);
            assert_eq!(chars[caret - 1], '\n');
            assert_eq!(chars[caret], '\n');
        }
    }
}
