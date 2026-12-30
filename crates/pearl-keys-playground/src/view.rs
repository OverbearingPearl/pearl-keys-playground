//! view --- The buffer as lines a terminal can draw, with the caret and the
//! mark made visible.
//!
//! `pearl-text` counts characters, not bytes: a Chinese character is one
//! step of the caret. This module walks those characters once, splits them
//! at line breaks, and styles the caret and the selected run. Nothing here
//! knows about ratatui; it returns spans a screen can use however it likes.

use crate::app::{App, Style as EditorStyle};
use crate::terminal::Support;
use crossterm::cursor::SetCursorStyle;
use pearl_text::Buffer;
use pearl_tui::fit::width_of;
use pearl_vim::{CursorShape, SelectionShape};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style, Style as UiStyle};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Padding, Paragraph, Wrap};

/// How many columns one character takes on the glass, as `pearl-tui` measures
/// it: a Chinese character is two cells and the caret counts the same cells.
fn char_width(c: char) -> usize {
    width_of(&c.to_string())
}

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
    lines_marked(buffer, SelectionShape::None, &[])
}

/// The same lines with the editor's own selection shape and search matches.
pub fn lines_marked(
    buffer: &Buffer,
    shape: SelectionShape,
    found: &[(usize, usize)],
) -> Vec<Line<'static>> {
    let selection = buffer.selection();
    let caret = buffer.caret();
    let mut rows: Vec<Vec<Span<'static>>> = vec![Vec::new()];
    let mut at = 0usize;
    let mut line = 0usize;
    let mut column = 0usize;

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
            line += 1;
            column = 0;
            continue;
        }
        let marked = match shape {
            SelectionShape::Characters { from, to } | SelectionShape::Lines { from, to } => {
                at >= from && at < to
            }
            SelectionShape::Block {
                first_line,
                last_line,
                first_column,
                last_column,
            } => {
                (first_line..=last_line).contains(&line)
                    && (first_column..=last_column).contains(&column)
            }
            _ => selection.is_some_and(|(from, to)| at >= from && at < to),
        } || found.iter().any(|(from, to)| at >= *from && at < *to);
        let mark = if at == caret {
            Mark::Caret
        } else if marked {
            Mark::Selected
        } else {
            Mark::Plain
        };
        rows.last_mut()
            .unwrap()
            .push(Span::styled(c.to_string(), style(mark)));
        at += 1;
        column += 1;
    }

    // A caret at the very end has no character of its own to reverse.
    if caret == at {
        rows.last_mut()
            .unwrap()
            .push(Span::styled(" ", style(Mark::Caret)));
    }

    rows.into_iter().map(Line::from).collect()
}

/// How many drawn rows a draft takes once long lines wrap at `width`.
///
/// A break starts a new row; a character that would pass the right edge is
/// carried to the next row instead. The host pages by these rows, not by
/// newlines, so a long unwrapped sentence still scrolls a screen at a time.
pub fn visual_rows(text: &str, width: usize) -> usize {
    let width = width.max(1);
    let mut rows = 1usize;
    let mut column = 0usize;
    for c in text.chars() {
        if c == '\n' {
            rows += 1;
            column = 0;
            continue;
        }
        let cells = char_width(c).max(1);
        if column > 0 && column + cells > width {
            rows += 1;
            column = 0;
        }
        column += cells;
    }
    rows
}

/// The drawn row the caret sits on, counting wrapped lines.
///
/// A caret at the end of a trailing break is on the empty row that break
/// opened; one before a character that wraps is still on the old row, which
/// is where the character will be drawn after it is typed.
pub fn caret_row(buffer: &Buffer, width: usize) -> usize {
    let width = width.max(1);
    let caret = buffer.caret();
    let mut row = 0usize;
    let mut column = 0usize;
    let mut at = 0usize;
    for c in buffer.text().chars() {
        if at == caret {
            return row;
        }
        if c == '\n' {
            row += 1;
            column = 0;
            at += 1;
            continue;
        }
        let cells = char_width(c).max(1);
        if column > 0 && column + cells > width {
            row += 1;
            column = 0;
        }
        column += cells;
        at += 1;
    }
    row
}

/// The terminal's own cursor shape for a caret. The editor names the shape,
/// this only says what to ask the terminal for. Pure so a story can name it
/// without a terminal. A terminal that cannot draw a shape keeps its own.
pub fn cursor_style(shape: CursorShape) -> SetCursorStyle {
    match shape {
        CursorShape::Block => SetCursorStyle::SteadyBlock,
        CursorShape::Bar => SetCursorStyle::SteadyBar,
        CursorShape::Underline => SetCursorStyle::SteadyUnderScore,
        _ => SetCursorStyle::DefaultUserShape,
    }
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
    lines_with_hints_marked(
        buffer,
        SelectionShape::None,
        &[],
        banner_rows,
        hint_rows,
        tint,
    )
}

pub fn lines_with_hints_marked(
    buffer: &Buffer,
    shape: SelectionShape,
    found: &[(usize, usize)],
    banner_rows: usize,
    hint_rows: usize,
    tint: Color,
) -> Vec<Line<'static>> {
    let mut rows = lines_marked(buffer, shape, found);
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
pub fn draw(area: Rect, frame: &mut Frame, editor: &mut App) {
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
    // The box spends one row on each border. The rows between are the page
    // the host can show, and the rows the editors' own long lines wrap into.
    editor.set_view_height(middle.height.saturating_sub(2) as usize);
    editor.follow_caret();

    let style = editor.style().name();
    let header = Line::from(vec![
        Span::styled(
            " pearl-keys-playground ",
            UiStyle::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(format!(
            "— {style} · F1 help · F2 style · F3 reset · F4 tier · F5 notice · Ctrl-Q quit"
        )),
    ]);
    frame.render_widget(Paragraph::new(header), top);

    let matches = editor.search_matches();
    let draft = Paragraph::new(lines_with_hints_marked(
        editor.buffer(),
        editor.selection_shape(),
        &matches,
        editor.banner_rows(),
        editor.hint_rows(),
        banner_tint(editor.style()),
    ))
    .wrap(Wrap { trim: false })
    .scroll((editor.view_top() as u16, 0))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .padding(Padding::horizontal(1))
            .title(format!(" {style} ")),
    );
    frame.render_widget(draft, middle);

    // The advice is outside the box now: its colour no longer has to
    // separate it from editable words. Share the status line's colour so
    // the two bottom rows read as one block of terminal state.
    let advice_ink = match editor.terminal().support() {
        Support::Full => Color::Green,
        Support::Degraded | Support::Legacy => Color::Yellow,
    };
    let advice: Vec<Line<'static>> = editor
        .advice()
        .into_iter()
        .map(|text| Line::from(Span::styled(text, UiStyle::default().fg(advice_ink))))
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
    } else if editor.notice_preview() {
        draw_notice(area, frame, editor);
    } else {
        // The reversed cell is a stand-in for a caret drawn on a screen the
        // terminal does not know about. Hand that cell to the terminal as a
        // real cursor instead: unmark it so it is not painted twice, and
        // leave the shape to `cursor_style`. The help page covers the draft,
        // so no cursor is placed while it is up.
        place_caret(frame, middle);
    }
}

/// Find the caret the draft drew -- the one reversed cell inside its box --
/// and hand it to the terminal as a real cursor. Paragraph wraps long rows,
/// so the caret's screen cell cannot be counted from its character index
/// alone; the drawn frame is the honest answer. The cell is unmarked so the
/// shape is painted once, by the terminal, rather than twice.
fn place_caret(frame: &mut Frame, area: Rect) {
    let mut found = None;
    for y in area.y..area.bottom() {
        for x in area.x..area.right() {
            if frame.buffer_mut()[(x, y)]
                .style()
                .add_modifier
                .contains(Modifier::REVERSED)
            {
                found = Some(ratatui::layout::Position::new(x, y));
                break;
            }
        }
        if found.is_some() {
            break;
        }
    }
    if let Some(at) = found {
        let style = frame.buffer_mut()[(at.x, at.y)].style();
        frame.buffer_mut()[(at.x, at.y)].set_style(style.remove_modifier(Modifier::REVERSED));
        frame.set_cursor_position(at);
    }
}

/// The narrowest a help column may get before splitting stops being useful.
const HELP_COLUMN_MIN: usize = 26;
/// One blank cell between help columns.
const HELP_GUTTER: usize = 1;

/// How many drawn rows a slice of help lines needs at a given column width.
///
/// Measured with the wrapper the page is drawn with (`Paragraph::line_count`),
/// not by counting cells: a word that does not fit moves to the next row as a
/// whole, so a cell count under-reports and a long list would be clipped.
pub fn help_height(lines: &[Line<'static>], from: usize, to: usize, width: usize) -> usize {
    let width = u16::try_from(width).unwrap_or(u16::MAX);
    Paragraph::new(lines[from..to].to_vec())
        .wrap(Wrap { trim: false })
        .line_count(width)
}

/// Choose the fewest columns that fit the page. When no count fits, take the
/// one that overflows least instead of clipping a fixed single column.
fn help_columns(lines: &[Line<'static>], inner: Rect) -> usize {
    if lines.is_empty() || inner.width == 0 {
        return 1;
    }
    let width = inner.width as usize;
    let height = inner.height as usize;
    let max_columns =
        ((width + HELP_GUTTER) / (HELP_COLUMN_MIN + HELP_GUTTER)).clamp(1, lines.len());
    let mut best = (1usize, usize::MAX);

    for columns in (1..=max_columns).rev() {
        let column_width = (width - (columns - 1) * HELP_GUTTER) / columns;
        if column_width == 0 {
            break;
        }
        let per_column = lines.len().div_ceil(columns);
        let tallest = (0..columns)
            .map(|column| {
                let start = column * per_column;
                let end = (start + per_column).min(lines.len());
                help_height(lines, start, end, column_width)
            })
            .max()
            .unwrap_or(0);
        if tallest <= height {
            return columns;
        }
        if tallest < best.1 {
            best = (columns, tallest);
        }
    }
    best.0
}

/// Draw the key list over the draft. It is a page, not a prompt: keys still
/// go to the editor, and F1 closes it again. Long lists flow into columns so
/// the last key stays visible without a scroll key.
/// The legacy startup notice as the screen would show it. `ground` prints
/// this before `Screen::enter`, waits for Enter, and clears it before the
/// first frame; the preview keeps that order visible on any machine.
fn draw_notice(area: Rect, frame: &mut Frame, editor: &App) {
    let width = area.width.saturating_sub(4).min(76).max(20);
    let height = area.height.saturating_sub(4).min(16).max(6);
    let rect = Rect {
        x: area.x + area.width.saturating_sub(width) / 2,
        y: area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    };
    frame.render_widget(Clear, rect);
    let body = match editor.notice_message() {
        Some(message) => {
            format!("{message}\n\nground() runs this before Screen::enter; Enter clears it.")
        }
        None => String::from(
            "no notice at this support tier.\n\nground() only stops for the legacy tier, before Screen::enter.",
        ),
    };
    let lines: Vec<Line<'static>> = body
        .lines()
        .map(|line| Line::raw(line.to_string()))
        .collect();
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title(" legacy notice (F5 closes) ")
        .border_style(UiStyle::default().fg(Color::Yellow));
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .block(block),
        rect,
    );
}

fn draw_help(area: Rect, frame: &mut Frame, editor: &App) {
    // Clear the whole pane, not just the page, so no banner lettering leaks
    // through the one-cell margin beside the rounded border.
    let cleared = Rect {
        x: area.x + 1,
        y: area.y + 2,
        width: area.width.saturating_sub(2),
        height: area.height.saturating_sub(5),
    };
    frame.render_widget(Clear, cleared);

    // Inset the page from both sides of the draft box so its own top and
    // bottom borders stay visible around the help panel.
    let page_area = Rect {
        x: area.x + 2,
        y: cleared.y,
        width: area.width.saturating_sub(4),
        height: cleared.height,
    };
    if page_area.height < 3 || page_area.width < 3 {
        return;
    }

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title(" keys ")
        .border_style(UiStyle::default().fg(Color::Cyan));
    let inner = block.inner(page_area);

    let rows = editor.keys();
    let marks = editor.key_marks();
    let key_width = rows
        .iter()
        .map(|(keys, _)| keys.chars().count())
        .max()
        .unwrap_or(0)
        .min(12);
    let lines: Vec<Line<'static>> = rows
        .into_iter()
        .zip(marks)
        .map(|((keys, meaning), mark)| {
            let mut spans = vec![
                Span::styled(
                    format!(" {keys:<key_width$} "),
                    UiStyle::default().fg(Color::Green),
                ),
                Span::raw(meaning.to_string()),
            ];
            if let Some(mark) = mark {
                spans.push(Span::styled(
                    format!("  {mark}"),
                    UiStyle::default().fg(Color::Yellow),
                ));
            }
            Line::from(spans)
        })
        .collect();

    let columns = help_columns(&lines, inner);
    let per_column = lines.len().div_ceil(columns);
    // Widths are the ones `help_columns` measured: every column is the same
    // and the leftover cells go to the last one. `Ratio` rounds columns a
    // cell or two narrower than measured, which wraps a key that was said
    // to fit.
    let width = inner.width as usize;
    let column_width = (width - (columns - 1) * HELP_GUTTER) / columns;
    let remainder = width - (columns * column_width + (columns - 1) * HELP_GUTTER);
    let mut constraints = Vec::with_capacity(columns * 2);
    for column in 0..columns {
        let extra = if column + 1 == columns { remainder } else { 0 };
        constraints.push(Constraint::Length((column_width + extra) as u16));
        if column + 1 < columns {
            constraints.push(Constraint::Length(HELP_GUTTER as u16));
        }
    }
    let chunks = Layout::horizontal(constraints).split(inner);
    for column in 0..columns {
        let start = column * per_column;
        let end = (start + per_column).min(lines.len());
        let page = Paragraph::new(lines[start..end].to_vec()).wrap(Wrap { trim: false });
        frame.render_widget(page, chunks[column * 2]);
    }
    frame.render_widget(block, page_area);
}
