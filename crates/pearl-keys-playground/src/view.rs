//! view --- The buffer as lines a terminal can draw, with the caret and the
//! mark made visible.
//!
//! `pearl-text` counts characters, not bytes: a Chinese character is one
//! step of the caret. This module walks those characters once, splits them
//! at line breaks, and styles the caret and the selected run. Nothing here
//! knows about ratatui; it returns spans a screen can use however it likes.

use crate::app::{App, Style as EditorStyle};
use pearl_text::Buffer;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style, Style as UiStyle};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};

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

/// Draw only the draft: banner, grey hints and the caret row.
///
/// The banner takes `tint`; the hint rows under it are grey, so both read as
/// guidance rather than words to type on. The terminal's advice is not here:
/// it belongs outside the editing box, on a row that stays put as the draft
/// grows. See `draw`.
pub fn lines_with_hints(
    buffer: &Buffer,
    banner_rows: usize,
    hint_rows: usize,
    tint: Color,
) -> Vec<Line<'static>> {
    let mut rows = lines(buffer);
    for row in rows.iter_mut().take(banner_rows) {
        for span in row.spans.iter_mut() {
            span.style = span.style.fg(tint).add_modifier(Modifier::BOLD);
        }
    }
    for row in rows.iter_mut().skip(banner_rows).take(hint_rows) {
        for span in row.spans.iter_mut() {
            span.style = span.style.fg(Color::Gray);
        }
    }
    rows
}

/// Draw the whole screen: header, the editing box, a fixed advice row and
/// the status footer. The advice sits below the box, never inside it, so a
/// long draft pushes the caret around without moving the terminal's note.
pub fn draw(area: Rect, frame: &mut Frame, editor: &App) {
    let [top, middle, advice_area, bottom] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(3),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(area);

    // The draft box wraps at its inside width; tell the editors so a reflow
    // lands on the same columns the screen draws.
    editor.set_draft_width(middle.width as usize);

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

    let draft = Paragraph::new(lines_with_hints(
        editor.buffer(),
        editor.banner_rows(),
        editor.hint_rows(),
        banner_tint(editor.style()),
    ))
    .wrap(Wrap { trim: false })
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title(format!(" {style} ")),
    );
    frame.render_widget(draft, middle);

    // The advice is outside the box now: its colour no longer has to
    // separate it from editable words. Share the status line's colour so
    // the two bottom rows read as one block of terminal state.
    let advice: Vec<Line<'static>> = editor
        .advice()
        .into_iter()
        .map(|text| Line::from(Span::styled(text, UiStyle::default().fg(Color::Yellow))))
        .collect();
    frame.render_widget(Paragraph::new(advice), advice_area);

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
fn draw_help(area: Rect, frame: &mut Frame, editor: &App) {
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
