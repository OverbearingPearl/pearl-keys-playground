//! playground-tests --- Stories for the host around the three editors.
//!
//! The editors' own stories live in their crates. These ones are about the
//! playground: that a key reaches the live style, that switching styles
//! clears the draft and puts a new banner under the caret, that host keys
//! stay out of the draft, and that the screen can see the caret and a query.

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use pearl_gwt::gwt;
use pearl_keys_playground::app::{App, Style};
use pearl_keys_playground::cli;
use pearl_keys_playground::keys::{Action, decode};
use pearl_keys_playground::terminal::{self, Encoding, Terminal};
use pearl_keys_playground::view;
use pearl_text::{Code, Key, Outcome};

/// Press a character in the live style.
fn type_key(editor: &mut App, c: char) -> Outcome {
    editor.press(Key::ch(c))
}

gwt! {
    given "a launch that asks for the version"
    when "the arguments are read before a terminal opens"
    then "the answer names this binary and its package version" {
        assert!(cli::version_requested(["pearl-keys", "--version"]));
        assert!(cli::version_requested(["pearl-keys", "-V"]));
        assert!(!cli::version_requested(["pearl-keys"]));
        assert_eq!(
            cli::version_line(),
            format!("pearl-keys {}", env!("CARGO_PKG_VERSION"))
        );
    }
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
    given "a playground that starts plain"
    when "F1 is open"
    then "the key list names undo, search, replace and the clipboard chords" {
        let editor = App::new();
        let keys: Vec<&str> = editor.keys().iter().map(|(keys, _)| *keys).collect();
        for wanted in ["C-z|C-y", "C-a", "C-SPC", "C-c|C-x|C-v", "C-f", "C-r"] {
            assert!(keys.contains(&wanted), "F1 dropped {wanted:?}: {keys:?}");
        }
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
    given "a plain field with words just typed"
    when "undo and redo arrive"
    then "the last letter goes back and comes forward" {
        let mut editor = App::new();
        type_key(&mut editor, 'a');
        type_key(&mut editor, 'b');
        editor.press(Key::ch('z').ctrl());
        assert!(editor.buffer().text().ends_with('a'), "undo did not run in the host");
        editor.press(Key::ch('y').ctrl());
        assert!(editor.buffer().text().ends_with("ab"), "redo did not run in the host");
    }
}

gwt! {
    given "a plain field with a find question open"
    when "its letters are typed"
    then "the status line names the question and the caret follows the match" {
        let mut editor = App::new();
        editor.press(Key::ch('f').ctrl());
        for c in "arrow".chars() {
            type_key(&mut editor, c);
        }
        assert!(editor.status().contains("Find:  arrow"), "{}", editor.status());
        let text = editor.buffer().text();
        let byte = text.find("arrow").expect("the sample has no arrow to find");
        let at = text[..byte].chars().count();
        assert_eq!(editor.buffer().caret(), at, "the caret did not reach the word");
        editor.press(Key::escape());
        assert!(!editor.status().contains("Find:  arrow"), "the question stayed open");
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
    then "it sits on the new line after that style's sample words" {
        let mut editor = App::new();
        editor.toggle_style();
        let text = editor.buffer().text();
        let chars: Vec<char> = text.chars().collect();
        assert_eq!(editor.buffer().caret(), chars.len());
        assert!(text.ends_with(Style::Vim.sample()));
        assert_eq!(chars[chars.len() - 1], '\n');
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
    given "the two keys a plain keyboard uses to read a long draft"
    when "PageUp and PageDown are decoded"
    then "they ask the host to move the view, not the editor" {
        assert_eq!(
            decode(KeyEvent::new(KeyCode::PageDown, KeyModifiers::NONE)),
            Some(Action::PageDown)
        );
        assert_eq!(
            decode(KeyEvent::new(KeyCode::PageUp, KeyModifiers::NONE)),
            Some(Action::PageUp)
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
    given "a caret on the line after the sample"
    when "the buffer is drawn as lines"
    then "a reversed space marks that line and the banner is untouched" {
        let editor = App::new();
        let lines = view::lines(editor.buffer());
        let banner = editor.banner_rows();
        let hints = editor.hint_rows();
        assert_eq!(lines.len(), banner + hints + 1);
        let blank = &lines[banner + hints];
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
    given "the three style logos"
    when "their lines are drawn"
    then "each is three rows of box-drawn lettering, not loose ASCII" {
        for style in [Style::Plain, Style::Vim, Style::Emacs] {
            let logo = style.banner();
            assert_eq!(logo.lines().count(), 3, "{logo}");
            assert!(
                logo.chars().any(|c| ('\u{2500}'..='\u{257f}').contains(&c)),
                "{logo}"
            );
        }
    }
}

gwt! {
    given "a window started in Ghostty before the host loop probes"
    when "the environment names it and the loop reports enhanced keys"
    then "the playground shows the name and the encoding without asking the tty itself" {
        let mut editor = App::with_terminal(terminal::named(Some("ghostty")));
        assert_eq!(editor.terminal().name(), "Ghostty");
        assert_eq!(editor.terminal().encoding(), Encoding::Plain);
        editor.set_enhanced(true);
        assert_eq!(
            editor.advice().join("\n"),
            "terminal: Ghostty   encoding: enhanced   support: full"
        );
        editor.set_enhanced(false);
        assert_eq!(
            editor.advice().join("\n"),
            "terminal: Ghostty   encoding: plain   support: degraded"
        );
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
    given "a terminal that answers"
    when "the advice is read in every style"
    then "every style shows the same single marked line of identity" {
        let mut editor = App::with_terminal(Terminal::new("Ghostty", Encoding::Enhanced));
        let first = editor.advice().join("\n");
        for _ in 0..3 {
            assert_eq!(editor.advice().join("\n"), first);
            editor.toggle_style();
        }
        assert_eq!(
            first,
            "terminal: Ghostty   encoding: enhanced   support: full"
        );
    }
}

gwt! {
    given "a terminal that stays silent"
    when "its advice is read"
    then "one marked line names it without style-specific notes" {
        let editor = App::with_terminal(Terminal::new("Terminal.app", Encoding::Plain));
        let advice = editor.advice().join("\n");
        assert_eq!(
            advice,
            "terminal: Terminal.app   encoding: plain   support: degraded"
        );
        assert!(!advice.contains("M-f"), "{advice}");
        assert!(!advice.contains("C-Space"), "{advice}");
    }
}

gwt! {
    given "the sample words in each style"
    when "they are read"
    then "they name only keys that style really answers" {
        let plain = Style::Plain.sample();
        assert!(plain.contains("arrow keys"), "{plain}");
        assert!(!plain.contains("w and b"), "{plain}");
        assert!(plain.contains("C-f"), "{plain}");
        assert!(plain.contains("Enter breaks the line"), "{plain}");
        assert!(!plain.contains("C-j"), "{plain}");

        let vim = Style::Vim.sample();
        assert!(vim.contains("w and b"), "{vim}");
        assert!(!vim.contains("C-f"), "{vim}");

        let emacs = Style::Emacs.sample();
        assert!(emacs.contains("C-f"), "{emacs}");
        assert!(emacs.contains("C-s"), "{emacs}");
        assert!(!emacs.contains("w and b"), "{emacs}");
    }
}

gwt! {
    given "a fresh draft in each style"
    when "its words are read"
    then "they are that style's own sample, not a shared one" {
        for (step, style) in [Style::Plain, Style::Vim, Style::Emacs]
            .into_iter()
            .enumerate()
        {
            let mut editor = App::new();
            for _ in 0..step {
                editor.toggle_style();
            }
            assert!(
                editor.buffer().text().contains(style.sample()),
                "style {style:?} did not draw its own sample"
            );
        }
    }
}

gwt! {
    given "a fresh screen in each style"
    when "the whole screen is rendered to a terminal buffer"
    then "advice shares the status colour outside the box and never moves" {
        use ratatui::backend::TestBackend;
        use ratatui::style::Color;
        use ratatui::Terminal;

        for step in 0..3 {
            let mut editor = App::new();
            for _ in 0..step {
                editor.toggle_style();
            }
            let backend = TestBackend::new(60, 24);
            let mut screen = Terminal::new(backend).unwrap();
            screen.draw(|f| view::draw(f.area(), f, &mut editor)).unwrap();

            let advice_y = screen.backend().buffer().area.height - 2;
            let read = |screen: &Terminal<TestBackend>, y: u16| -> (Color, String) {
                let buf = screen.backend().buffer();
                let text = (0..buf.area.width)
                    .map(|x| buf[(x, y)].symbol().to_string())
                    .collect();
                (buf[(0, y)].fg, text)
            };
            let (fg, text) = read(&screen, advice_y);
            assert_eq!(fg, Color::Yellow, "advice row: {text}");
            assert_eq!(fg, read(&screen, screen.backend().buffer().area.height - 1).0);
            assert!(text.starts_with("terminal: unknown terminal"), "{text}");
            // The box border is above the advice, not below it.
            assert!(read(&screen, advice_y - 1).1.starts_with('╰'));

            // Type past the box: the advice stays on its fixed row.
            for c in "line after line".chars() {
                editor.press(Key::new(Code::Enter));
                type_key(&mut editor, c);
            }
            screen.draw(|f| view::draw(f.area(), f, &mut editor)).unwrap();
            let (fg, text) = read(&screen, advice_y);
            assert_eq!(fg, Color::Yellow, "advice moved: {text}");
            assert!(text.starts_with("terminal: unknown terminal"), "{text}");
        }
    }
}

gwt! {
    given "the three styles"
    when "their screens are drawn"
    then "each banner is tinted and every hint row is grey" {
        use ratatui::style::Color;

        assert_eq!(view::banner_tint(Style::Plain), Color::Gray);
        assert_eq!(view::banner_tint(Style::Vim), Color::Green);
        assert_eq!(view::banner_tint(Style::Emacs), Color::Cyan);

        let editor = App::new();
        let rows = view::lines_with_hints(
            editor.buffer(),
            editor.banner_rows(),
            editor.hint_rows(),
            view::banner_tint(editor.style()),
        );
        assert_eq!(rows[0].spans[0].style.fg, Some(Color::Gray));
        assert_eq!(rows[editor.banner_rows() - 1].spans[0].style.fg, Some(Color::Gray));
        for row in rows
            .iter()
            .skip(editor.banner_rows())
            .take(editor.hint_rows())
        {
            assert_eq!(row.spans[0].style.fg, Some(Color::Gray));
        }
        // The draft ends at the caret; advice is drawn outside this buffer.
        assert_eq!(rows.len(), editor.banner_rows() + editor.hint_rows() + 1);
    }
}

gwt! {
    given "a fresh playground in each style"
    when "letters are typed the way that style begins writing"
    then "all three insert the text and echo it on the caret's new line" {
        for style in [0, 1, 2] {
            let mut editor = App::new();
            for _ in 0..style {
                editor.toggle_style();
            }
            // Vim opens in Normal, where letters move rather than write.
            if style == 1 {
                type_key(&mut editor, 'i');
            }
            let caret = editor.buffer().caret();
            for c in "abc".chars() {
                type_key(&mut editor, c);
            }
            assert!(
                editor.buffer().text().contains("abc"),
                "style {style} did not echo typing"
            );
            assert_eq!(editor.buffer().caret(), caret + 3);
        }
    }
}

gwt! {
    given "the caret after a style switch"
    when "the buffer's characters are read"
    then "it sits at the end of that style's sample, ready for the next key" {
        for style in [0, 1, 2] {
            let mut editor = App::new();
            for _ in 0..style {
                editor.toggle_style();
            }
            let text = editor.buffer().text();
            let caret = editor.buffer().caret();
            assert_eq!(caret, text.chars().count());
            assert!(text.ends_with(editor.style().sample()));
        }
    }
}

gwt! {
    given "a playground in each style"
    when "Enter is pressed on the caret line"
    then "a line break is inserted and the caret follows it" {
        for style in [0, 1, 2] {
            let mut editor = App::new();
            for _ in 0..style {
                editor.toggle_style();
            }
            let before = editor.buffer().text().to_string();
            let caret = editor.buffer().caret();
            let outcome = editor.press(Key::new(Code::Enter));
            assert_eq!(outcome, Outcome::Handled, "style {style}");
            assert_eq!(
                editor.buffer().text().chars().count(),
                before.chars().count() + 1,
                "style {style}"
            );
            assert_eq!(editor.buffer().caret(), caret + 1, "style {style}");
        }
    }
}

gwt! {
    given "a draft whose caret has reached the last row the box can show"
    when "Enter is pressed in each style"
    then "the new line and the caret are both still inside the box" {
        use ratatui::backend::TestBackend;
        use ratatui::Terminal;

        for style in 0..3 {
            let mut editor = App::new();
            for _ in 0..style {
                editor.toggle_style();
            }
            // Vim begins in Normal, where a letter moves rather than writes.
            if style == 1 {
                editor.press(Key::ch('i'));
            }
            editor.set_view_height(8);
            for _ in 0..20 {
                editor.press(Key::new(Code::Enter));
            }
            assert!(editor.view_top() > 0, "style {style} never followed the caret");

            let backend = TestBackend::new(50, 13); // eight rows inside the box
            let mut screen = Terminal::new(backend).unwrap();
            screen.draw(|f| view::draw(f.area(), f, &mut editor)).unwrap();
            let at = screen.backend().cursor_position();
            assert!(
                at.y >= 2 && at.y <= 9,
                "style {style} drew the caret outside the box: {at:?}"
            );
            assert!(
                editor.buffer().text().matches('\n').count() >= 20,
                "style {style} stopped taking newlines"
            );
        }
    }
}

gwt! {
    given "a draft taller than the draft box in each style"
    when "that style's own page keys are pressed"
    then "the host moves the view by a page, half a page and one row" {
        for style in 0..3 {
            let mut editor = App::new();
            for _ in 0..style {
                editor.toggle_style();
            }
            editor.set_view_height(8);
            editor.paste(&"line\n".repeat(40));
            assert_eq!(editor.view_top(), 0, "style {style} started scrolled");

            match style {
                0 => {
                    editor.page(8);
                    assert_eq!(editor.view_top(), 8);
                    editor.page(-8);
                    assert_eq!(editor.view_top(), 0);
                }
                1 => {
                    editor.press(Key::ch('f').ctrl());
                    assert_eq!(editor.view_top(), 8, "C-f did not page down");
                    editor.press(Key::ch('b').ctrl());
                    assert_eq!(editor.view_top(), 0, "C-b did not page up");
                    editor.press(Key::ch('d').ctrl());
                    assert_eq!(editor.view_top(), 4, "C-d did not scroll half a page");
                    editor.press(Key::ch('u').ctrl());
                    assert_eq!(editor.view_top(), 0, "C-u did not scroll back");
                    editor.press(Key::ch('e').ctrl());
                    assert_eq!(editor.view_top(), 1, "C-e did not scroll one row");
                    editor.press(Key::ch('y').ctrl());
                    assert_eq!(editor.view_top(), 0, "C-y did not scroll back one row");
                }
                2 => {
                    editor.press(Key::ch('v').ctrl());
                    assert_eq!(editor.view_top(), 8, "C-v did not page down");
                    editor.press(Key::ch('v').alt());
                    assert_eq!(editor.view_top(), 0, "M-v did not page up");
                }
                _ => unreachable!(),
            }
        }
    }
}

gwt! {
    given "an emacs playground with outside words on the clipboard"
    when "C-v pages the draft and C-y is pressed afterwards"
    then "paging leaves the clipboard alone and C-y still pastes" {
        let board = std::sync::Arc::new(FakeClipboard::words("outside words"));
        let mut editor = App::new().with_clipboard(board.clone());
        editor.toggle_style();
        editor.toggle_style();
        editor.set_view_height(8);
        editor.paste(&"line\n".repeat(40));

        editor.press(Key::ch('v').ctrl());
        assert_eq!(editor.view_top(), 8);
        assert!(!editor.buffer().text().contains("outside words"));
        assert_eq!(board.counts(), (0, 0));

        editor.press(Key::ch('y').ctrl());
        assert!(editor.buffer().text().contains("outside words"));
        assert_eq!(board.counts(), (1, 0));
    }
}

gwt! {
    given "a vim draft whose caret is below the visible page"
    when "z then t, z then z and z then b are pressed"
    then "the host puts the caret row at the top, middle and bottom" {
        let mut editor = App::new();
        editor.toggle_style();
        editor.set_view_height(8);
        editor.paste(&"line\n".repeat(40));
        editor.press(Key::ch('g'));
        editor.press(Key::ch('g'));
        for _ in 0..20 {
            editor.press(Key::ch('j'));
        }
        let row = view::caret_row(editor.buffer(), editor.reflow_width());
        let bottom = editor.max_top();
        assert!(row > 8 && bottom >= row, "caret row {row}, bottom {bottom}");

        editor.page(isize::MAX / 2);
        editor.press(Key::ch('z'));
        editor.press(Key::ch('t'));
        assert_eq!(editor.view_top(), row);

        editor.press(Key::ch('z'));
        editor.press(Key::ch('z'));
        assert_eq!(editor.view_top(), row.saturating_sub(4));

        editor.press(Key::ch('z'));
        editor.press(Key::ch('b'));
        assert_eq!(editor.view_top(), row + 1 - 8);
    }
}

gwt! {
    given "a playground in each style"
    when "the status line is read"
    then "it names the host keys that page the draft" {
        for (style, keys) in ["PgUp|PgDn", "C-f|C-b", "C-v|M-v"].into_iter().enumerate() {
            let mut editor = App::new();
            for _ in 0..style {
                editor.toggle_style();
            }
            assert!(
                editor.status().contains(keys),
                "style {style} did not name its page keys: {}",
                editor.status()
            );
        }
    }
}

gwt! {
    given "a playground whose draft box is drawn in a narrow pane"
    when "a key reaches the live editor"
    then "both editors reflow to the box's inside width" {
        let mut editor = App::new();
        editor.set_draft_width(41); // two columns of box border, two of padding
        assert_eq!(editor.reflow_width(), 37);
        editor.press(Key::ch('x'));
        assert_eq!(editor.editor_widths(), (37, 37));
    }
}

gwt! {
    given "a host that resizes the glass"
    when "a key arrives before any redraw"
    then "the new width still reaches both editors" {
        let mut editor = App::new();
        editor.set_draft_width(121);
        editor.press(Key::ch('x'));
        assert_eq!(editor.editor_widths(), (117, 117));
        // No draw between the resize and the key. The width the host reports
        // is enough; a stale value from the last frame would fold too wide.
        editor.set_draft_width(31);
        editor.press(Key::ch('y'));
        assert_eq!(editor.editor_widths(), (27, 27));
    }
}

gwt! {
    given "the help pages in all three styles"
    when "F1 is open on a 140 by 40 screen"
    then "every key row is drawn and the long vim list flows into columns" {
        use ratatui::backend::TestBackend;
        use ratatui::style::Color;
        use ratatui::Terminal;
        use std::collections::HashMap;

        for step in 0..3 {
            let mut editor = App::new();
            for _ in 0..step {
                editor.toggle_style();
            }
            editor.toggle_help();
            let backend = TestBackend::new(140, 40);
            let mut screen = Terminal::new(backend).unwrap();
            screen.draw(|f| view::draw(f.area(), f, &mut editor)).unwrap();
            let buf = screen.backend().buffer();

            let green_keys = |needle: &str| -> Vec<(u16, u16)> {
                let len = needle.chars().count() as u16;
                let mut found = Vec::new();
                for y in 0..buf.area.height {
                    for x in 0..buf.area.width.saturating_sub(len - 1) {
                        let text: String = (x..x + len)
                            .map(|cx| buf[(cx, y)].symbol())
                            .collect();
                        if text == needle && buf[(x, y)].fg == Color::Green {
                            found.push((x, y));
                        }
                    }
                }
                found
            };

            let mut by_row: HashMap<u16, Vec<u16>> = HashMap::new();
            for (keys, _) in editor.keys() {
                let places = green_keys(keys);
                assert!(!places.is_empty(), "style {step} lost key {keys:?}");
                for (x, y) in places {
                    by_row.entry(y).or_default().push(x);
                }
            }
            if step == 1 {
                assert!(
                    by_row.values().any(|xs| xs.len() >= 2),
                    "vim help did not use more than one column"
                );
            }
        }
    }
}

gwt! {
    given "an F1 help page over the draft"
    when "the screen is rendered on 100 by 24"
    then "both boxes have rounded corners and the help page leaves the draft borders visible" {
        use ratatui::backend::TestBackend;
        use ratatui::Terminal;

        let mut editor = App::new();
        editor.toggle_style();
        editor.toggle_help();
        let backend = TestBackend::new(100, 24);
        let mut screen = Terminal::new(backend).unwrap();
        screen.draw(|f| view::draw(f.area(), f, &mut editor)).unwrap();
        let buf = screen.backend().buffer();

        assert_eq!(buf[(0, 1)].symbol(), "╭");
        assert_eq!(buf[(0, 21)].symbol(), "╰");
        assert_eq!(buf[(2, 2)].symbol(), "╭");

        let advice_y = buf.area.height - 2;
        let draft_bottom = advice_y - 1;
        let help_bottom = (3..advice_y)
            .find(|&y| buf[(2, y)].symbol() == "╰")
            .expect("the help box has no rounded bottom-left corner");
        assert_eq!(
            help_bottom,
            draft_bottom - 1,
            "help box does not leave the draft's bottom border visible"
        );
        assert_eq!(buf[(2, help_bottom + 1)].symbol(), "─");
    }
}

gwt! {
    given "a caret shape"
    when "the terminal is asked for its cursor"
    then "it names the matching shape" {
        use crossterm::cursor::SetCursorStyle;
        assert_eq!(
            view::cursor_style(pearl_vim::CursorShape::Block),
            SetCursorStyle::SteadyBlock
        );
        assert_eq!(
            view::cursor_style(pearl_vim::CursorShape::Bar),
            SetCursorStyle::SteadyBar
        );
        assert_eq!(
            view::cursor_style(pearl_vim::CursorShape::Underline),
            SetCursorStyle::SteadyUnderScore
        );
    }
}

gwt! {
    given "vim normal mode"
    when "the caret shape is read"
    then "it is a block" {
        let mut editor = App::new();
        editor.toggle_style();
        editor.press(Key::escape());
        assert_eq!(editor.style(), Style::Vim);
        assert_eq!(editor.caret_shape(), pearl_vim::CursorShape::Block);
    }
}

gwt! {
    given "vim insert mode"
    when "the caret shape is read"
    then "it is a bar" {
        let mut editor = App::new();
        editor.toggle_style();
        assert_eq!(editor.caret_shape(), pearl_vim::CursorShape::Block);
        type_key(&mut editor, 'i');
        assert_eq!(editor.caret_shape(), pearl_vim::CursorShape::Bar);
    }
}

gwt! {
    given "a plain field and an emacs draft"
    when "the caret shape is read"
    then "both keep the bar of a text field" {
        let editor = App::new();
        assert_eq!(editor.caret_shape(), pearl_vim::CursorShape::Bar);
        let mut editor = App::new();
        editor.toggle_style();
        editor.toggle_style();
        assert_eq!(editor.style(), Style::Emacs);
        assert_eq!(editor.caret_shape(), pearl_vim::CursorShape::Bar);
    }
}

gwt! {
    given "a draft box drawn on the screen"
    when "the frame is rendered"
    then "the draft text and the caret start one cell inside the left border" {
        use ratatui::backend::TestBackend;
        use ratatui::Terminal;

        let mut editor = App::new();
        let backend = TestBackend::new(60, 24);
        let mut screen = Terminal::new(backend).unwrap();
        screen.draw(|f| view::draw(f.area(), f, &mut editor)).unwrap();
        let buf = screen.backend().buffer();

        // Row 1 is the top border; the banner is the first draft row.
        assert_eq!(buf[(0, 1)].symbol(), "╭");
        assert_eq!(buf[(1, 2)].symbol(), " ", "the banner touches the left border");
        assert_eq!(buf[(2, 2)].symbol(), "┏", "the banner skipped the padding column");
        let at = screen.backend().cursor_position();
        assert_eq!(at.x, 2, "the caret is not inside the left padding");
    }
}

gwt! {
    given "a draft with a long line typed into it"
    when "the frame is rendered"
    then "the text wraps before the right padding and never touches the border" {
        use ratatui::backend::TestBackend;
        use ratatui::Terminal;

        let mut editor = App::new();
        for _ in 0..120 {
            editor.press(Key::ch('x'));
        }
        let backend = TestBackend::new(60, 24);
        let mut screen = Terminal::new(backend).unwrap();
        screen.draw(|f| view::draw(f.area(), f, &mut editor)).unwrap();
        let buf = screen.backend().buffer();

        let right_border = buf.area.width - 1;
        let padding = right_border - 1;
        let written: Vec<u16> = (2..buf.area.height - 2)
            .filter(|&y| (2..padding).any(|x| buf[(x, y)].symbol() == "x"))
            .collect();
        assert!(written.len() >= 2, "the long line did not wrap: {written:?}");
        for y in written {
            assert_eq!(
                buf[(padding, y)].symbol(),
                " ",
                "text leaked into the right padding on row {y}"
            );
            assert_eq!(buf[(right_border, y)].symbol(), "│");
        }
    }
}

gwt! {
    given "a draft drawn with a caret"
    when "the frame is rendered"
    then "the terminal cursor stands where the caret was and the cell is not reversed twice" {
        use ratatui::backend::TestBackend;
        use ratatui::style::Modifier;
        use ratatui::Terminal;

        let mut editor = App::new();
        let backend = TestBackend::new(60, 24);
        let mut screen = Terminal::new(backend).unwrap();
        screen.draw(|f| view::draw(f.area(), f, &mut editor)).unwrap();
        let at = screen.backend().cursor_position();
        let cell = screen.backend().buffer()[(at.x, at.y)].clone();
        assert!(
            !cell.style().add_modifier.contains(Modifier::REVERSED),
            "the caret cell is still painted as a fake cursor"
        );
        assert!(cell.symbol() != "", "no cell under the real cursor");
        // The caret begins on the empty row under the banner, inside the box.
        assert!(at.x > 0 && at.y > 0, "cursor left at the origin: {at:?}");
    }
}

gwt! {
    given "a help page over the draft"
    when "the frame is rendered"
    then "no caret cell is left reversed for a cursor to stand on" {
        use ratatui::backend::TestBackend;
        use ratatui::style::Modifier;
        use ratatui::Terminal;

        let mut editor = App::new();
        editor.toggle_help();
        let backend = TestBackend::new(100, 24);
        let mut screen = Terminal::new(backend).unwrap();
        screen.draw(|f| view::draw(f.area(), f, &mut editor)).unwrap();
        let buf = screen.backend().buffer();
        let reversed = (0..buf.area.width)
            .flat_map(|x| (0..buf.area.height).map(move |y| (x, y)))
            .filter(|(x, y)| buf[(*x, *y)].style().add_modifier.contains(Modifier::REVERSED))
            .count();
        assert_eq!(reversed, 0, "the help page left a caret behind");
    }
}

gwt! {
    given "an emacs playground holding a long draft"
    when "C-l is pressed three times"
    then "the caret's row goes middle, top and bottom without editing" {
        let mut editor = App::new();
        while editor.style() != Style::Emacs {
            editor.toggle_style();
        }
        let words = (1..=30)
            .map(|n| format!("line {n}"))
            .collect::<Vec<_>>()
            .join("\n");
        editor.paste(&words);
        editor.set_view_height(8);
        for _ in 0..15 {
            editor.press(Key::ch('p').ctrl());
        }
        let caret = view::caret_row(editor.buffer(), editor.reflow_width());

        let recenter = Outcome::Host(pearl_text::Command::Recenter);
        assert_eq!(editor.press(Key::ch('l').ctrl()), recenter);
        assert_eq!(editor.view_top(), caret - 4, "C-l did not centre");
        assert_eq!(editor.press(Key::ch('l').ctrl()), recenter);
        assert_eq!(editor.view_top(), caret, "C-l did not go to the top");
        assert_eq!(editor.press(Key::ch('l').ctrl()), recenter);
        assert_eq!(editor.view_top(), caret + 1 - 8, "C-l did not go to the bottom");
        assert!(
            editor.buffer().text().ends_with(&words),
            "recentering wrote in the draft"
        );
    }
}

gwt! {
    given "an emacs playground"
    when "a number follows C-u and a delete arrives"
    then "the editor repeats the delete in the host's draft" {
        let mut editor = App::new();
        while editor.style() != Style::Emacs {
            editor.toggle_style();
        }
        editor.paste("abcdef");
        editor.press(Key::ch('a').ctrl());
        for key in [Key::ch('u').ctrl(), Key::ch('3'), Key::ch('d').ctrl()] {
            editor.press(key);
        }
        assert!(
            editor.buffer().text().ends_with("def"),
            "the count did not delete three characters"
        );
        assert!(!editor.buffer().text().contains("abcdef"));
    }
}

#[derive(Debug)]
struct FakeClipboard {
    reads: std::sync::atomic::AtomicUsize,
    words: std::sync::Mutex<Option<String>>,
    written: std::sync::Mutex<Vec<String>>,
}

impl FakeClipboard {
    fn words(text: &str) -> Self {
        Self {
            reads: std::sync::atomic::AtomicUsize::new(0),
            words: std::sync::Mutex::new(Some(text.to_string())),
            written: std::sync::Mutex::new(Vec::new()),
        }
    }
    fn counts(&self) -> (usize, usize) {
        (
            self.reads.load(std::sync::atomic::Ordering::Relaxed),
            self.written.lock().unwrap().len(),
        )
    }
}

impl pearl_clipboard::Clipboard for FakeClipboard {
    fn read_picture(&self) -> Option<pearl_clipboard::ClipboardPicture> {
        None
    }
    fn read_text(&self) -> Option<String> {
        self.reads
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.words.lock().unwrap().clone()
    }
    fn write_text(&self, words: &str) -> bool {
        *self.words.lock().unwrap() = Some(words.to_string());
        self.written.lock().unwrap().push(words.to_string());
        true
    }
}

gwt! {
    given "a plain playground and words on the system clipboard"
    when "the words are pasted into the draft"
    then "they land as text and no editor is involved" {
        let board = std::sync::Arc::new(FakeClipboard::words("outside words"));
        let mut editor = App::new().with_clipboard(board.clone());
        editor.paste("outside words");
        assert!(editor.buffer().text().contains("outside words"));
        assert_eq!(board.counts(), (0, 0));
    }
}

gwt! {
    given "a vim playground and words on the system clipboard"
    when "normal-mode p is pressed"
    then "the same shared words land through vim's register" {
        let board = std::sync::Arc::new(FakeClipboard::words("outside words"));
        let mut editor = App::new().with_clipboard(board.clone());
        editor.toggle_style();
        editor.press(Key::escape());
        editor.press(Key::ch('p'));
        assert!(editor.buffer().text().contains("outside words"));
        assert_eq!(board.counts(), (1, 0));
    }
}

gwt! {
    given "an emacs playground and words on the system clipboard"
    when "C-y is pressed"
    then "the same shared words land through the kill ring" {
        let board = std::sync::Arc::new(FakeClipboard::words("outside words"));
        let mut editor = App::new().with_clipboard(board.clone());
        editor.toggle_style();
        editor.toggle_style();
        editor.press(Key::ch('y').ctrl());
        assert!(editor.buffer().text().contains("outside words"));
        assert_eq!(board.counts(), (1, 0));
    }
}

gwt! {
    given "an emacs playground with a kill"
    when "the kill key is pressed"
    then "the words are mirrored out to the system clipboard" {
        let board = std::sync::Arc::new(FakeClipboard::words("stale"));
        let mut editor = App::new().with_clipboard(board.clone());
        editor.toggle_style();
        editor.toggle_style();
        editor.paste("kill me");
        editor.press(Key::ch('a').ctrl());
        editor.press(Key::ch('k').ctrl());
        assert_eq!(board.counts(), (0, 1));
        assert!(
            board.written.lock().unwrap().iter().any(|w| w.contains("kill me")),
            "the playground kill did not reach the shared clipboard"
        );
    }
}

gwt! {
    given "a plain playground and words on the system clipboard"
    when "C-v is pressed"
    then "the words land without being copied back" {
        let board = std::sync::Arc::new(FakeClipboard::words("external"));
        let mut editor = App::new().with_clipboard(board.clone());
        editor.press(Key::ch('v').ctrl());
        assert!(editor.buffer().text().ends_with("external"));
        assert_eq!(board.counts(), (1, 0));
    }
}

gwt! {
    given "a plain selection already copied"
    when "C-c is pressed again"
    then "the same words are written twice without reading" {
        let board = std::sync::Arc::new(FakeClipboard::words(""));
        let mut editor = App::new().with_clipboard(board.clone());
        editor.press(Key::ch('a').ctrl());
        editor.press(Key::ch('c').ctrl());
        editor.press(Key::ch('c').ctrl());
        assert_eq!(board.counts(), (0, 2));
        assert_eq!(board.written.lock().unwrap().as_slice(), [editor.buffer().text(); 2]);
    }
}

gwt! {
    given "a plain copy replaced on the clipboard by another application"
    when "a letter is typed"
    then "the clipboard is neither read nor overwritten" {
        let board = std::sync::Arc::new(FakeClipboard::words(""));
        let mut editor = App::new().with_clipboard(board.clone());
        editor.press(Key::ch('a').ctrl());
        editor.press(Key::ch('c').ctrl());
        *board.words.lock().unwrap() = Some("external".to_string());
        type_key(&mut editor, 'a');
        assert_eq!(board.counts(), (0, 1));
        assert_eq!(board.words.lock().unwrap().as_deref(), Some("external"));
    }
}

gwt! {
    given "a vim line already yanked and another yank pending"
    when "the second y completes the yank"
    then "only the two complete yanks write the line" {
        let board = std::sync::Arc::new(FakeClipboard::words(""));
        let mut editor = App::new().with_clipboard(board.clone());
        editor.toggle_style();
        editor.paste("line");
        for c in "yyy".chars() {
            type_key(&mut editor, c);
        }
        assert_eq!(board.counts(), (0, 1));
        type_key(&mut editor, 'y');
        assert_eq!(board.counts(), (0, 2));
        assert_eq!(board.written.lock().unwrap().as_slice(), ["line\n"; 2]);
    }
}

gwt! {
    given "a vim search prompt"
    when "p is typed"
    then "the letter goes into the query without reading the clipboard" {
        let board = std::sync::Arc::new(FakeClipboard::words("external"));
        let mut editor = App::new().with_clipboard(board.clone());
        editor.toggle_style();
        type_key(&mut editor, '/');
        type_key(&mut editor, 'p');
        assert_eq!(editor.vim().query().unwrap().text(), "p");
        assert_eq!(board.counts(), (0, 0));
    }
}

gwt! {
    given "an emacs kill at the end of the draft"
    when "C-k has nothing left to kill"
    then "the previous kill is not copied again" {
        let board = std::sync::Arc::new(FakeClipboard::words(""));
        let mut editor = App::new().with_clipboard(board.clone());
        editor.toggle_style();
        editor.toggle_style();
        editor.paste("gone");
        editor.press(Key::ch('a').ctrl());
        editor.press(Key::ch('k').ctrl());
        editor.press(Key::ch('k').ctrl());
        assert_eq!(board.counts(), (0, 1));
    }
}

gwt! {
    given "a vim line yanked into register a"
    when "the named register is put"
    then "the local line returns without touching the system clipboard" {
        let board = std::sync::Arc::new(FakeClipboard::words("external"));
        let mut editor = App::new().with_clipboard(board.clone());
        editor.toggle_style();
        editor.paste("local");
        for c in "\"ayy\"a".chars() {
            type_key(&mut editor, c);
        }
        type_key(&mut editor, 'p');
        assert_eq!(editor.buffer().text().matches("local").count(), 2);
        assert_eq!(board.counts(), (0, 0));
    }
}

gwt! {
    given "a draft of Chinese characters in a narrow window"
    when "its rows and the help height are measured"
    then "each character counts as two columns, as pearl-tui measures them" {
        // "你好世" is three characters but six cells: at four columns the
        // third wraps onto a second row. Counting characters would call it one.
        assert_eq!(view::visual_rows("你好世", 4), 2);
        let mut buffer = pearl_text::Buffer::new("你好世");
        buffer.set_caret(2);
        assert_eq!(view::caret_row(&buffer, 4), 0, "a caret before the wrap");
        buffer.set_caret(3);
        assert_eq!(view::caret_row(&buffer, 4), 1, "a caret after the wrap");
        let line = ratatui::text::Line::raw("你好世");
        assert_eq!(view::help_height(std::slice::from_ref(&line), 0, 1, 4), 2);
    }
}
