//! view --- The buffer as lines a terminal can draw, with the caret and the
//! mark made visible.
//!
//! `pearl-text` counts characters, not bytes: a Chinese character is one
//! step of the caret. This module walks those characters once, splits them
//! at line breaks, and styles the caret and the selected run. Nothing here
//! knows about ratatui; it returns spans a screen can use however it likes.

use crate::app::Style as EditorStyle;
use pearl_text::Buffer;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

/// How one character is drawn: as text, as the caret, or as part of a mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Plain,
    Caret,
    Selected,
}

/// The style a character gets from its mark. The caret wins over a mark: a
/// person needs to see where the next key lands even inside a selection.
fn style(mark: Mark) -> Style {
    match mark {
        Mark::Plain => Style::default(),
        Mark::Caret => Style::default().add_modifier(Modifier::REVERSED),
        Mark::Selected => Style::default().add_modifier(Modifier::UNDERLINED),
    }
}

/// Split the buffer into styled lines. A trailing break produces an empty
/// last line, so the caret can sit after the final newline and still be seen.
pub fn lines(buffer: &Buffer) -> Vec<Line<'static>> {
    let selection = buffer.selection();
    let caret = buffer.caret();
    let mut rows: Vec<Vec<Span<'static>>> = vec![Vec::new()];
    let mut at = 0usize;

    for c in buffer.text().chars() {
        if c == '\n' {
            // A caret on an empty line has no character to reverse. Draw a
            // space before the break so the hand can see where keys land.
            if at == caret {
                rows.last_mut()
                    .unwrap()
                    .push(Span::styled(" ", style(Mark::Caret)));
            }
            rows.push(Vec::new());
            at += 1;
            continue;
        }
        let mark = if at == caret {
            Mark::Caret
        } else if selection.is_some_and(|(from, to)| at >= from && at < to) {
            Mark::Selected
        } else {
            Mark::Plain
        };
        rows.last_mut()
            .unwrap()
            .push(Span::styled(c.to_string(), style(mark)));
        at += 1;
    }

    // A caret at the very end has no character of its own to reverse.
    if caret == at {
        rows.last_mut()
            .unwrap()
            .push(Span::styled(" ", style(Mark::Caret)));
    }

    rows.into_iter().map(Line::from).collect()
}

/// One quiet colour per style, used on the banner only.
///
/// A rainbow logo is noise when a person is trying to feel the keys; a
/// single tint still tells the three apart at a glance, and reinforces the
/// switch without pulling the eye off the words being typed.
pub fn banner_tint(style: EditorStyle) -> Color {
    match style {
        EditorStyle::Plain => Color::Gray,
        EditorStyle::Vim => Color::Green,
        EditorStyle::Emacs => Color::Cyan,
    }
}

/// Draw the buffer with the terminal's advice just below the caret.
///
/// The advice is overlay text, not part of the draft: a person can type on
/// the blank line under the banner without editing the explanation, and a
/// style switch replaces both together. The banner rows take `tint`; the
/// words and the advice keep their own colours.
pub fn lines_with_advice(
    buffer: &Buffer,
    banner_rows: usize,
    advice: &[String],
    tint: Color,
) -> Vec<Line<'static>> {
    let mut rows = lines(buffer);
    for row in rows.iter_mut().take(banner_rows) {
        for span in row.spans.iter_mut() {
            span.style = span.style.fg(tint).add_modifier(Modifier::BOLD);
        }
    }
    let at = (banner_rows + 1).min(rows.len());
    for (index, text) in advice.iter().enumerate() {
        let content = if index == 0 {
            Span::styled(text.clone(), Style::default().fg(Color::DarkGray))
        } else {
            Span::raw(text.clone())
        };
        rows.insert(at + index, Line::from(content));
    }
    rows
}
