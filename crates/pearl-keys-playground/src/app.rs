//! app --- The playground's state: one buffer, three editors, and a host's
//! decisions about style, help and the keys a terminal owns.
//!
//! This crate is a host, not an editor. `pearl-text`, `pearl-vim` and
//! `pearl-emacs` decide what a key means; this module feeds them that key
//! and keeps the state a screen needs to draw -- which style is live,
//! whether the help page is up, and what the last host command was. The
//! terminal itself is in `main`; everything here can be driven by a story
//! without one.

use crate::terminal::{Encoding, Support, Terminal};
use crate::view;
use pearl_clipboard::AnyClipboard;
use pearl_emacs::Emacs;
use pearl_text::{Buffer, Code, Command, Key, Outcome, Plain};
use pearl_vim::{CursorShape, Mode, Register, Vim};

/// Words to try under the plain banner. Plain types without a mode, but it
/// still knows undo, the clipboard and a find or replace question.
const PLAIN_SAMPLE: &str = "\
Walk with the arrow keys, Home and End go to the line's bounds.
Backspace and Del erase; Enter breaks the line.
C-z undoes, C-y redoes; C-a C-c C-x C-v copy and paste.
C-f finds, C-r replaces; Tab trades the two halves of a replace.
Type anywhere; Esc hands the words in.
";

/// Words to try under the vim banner. Every key here is in vim's table.
const VIM_SAMPLE: &str = "\
Move with w and b, change with c and d, repeat with a dot.
Try /shape then n, or x to erase the character under the caret.
Press i to write, Esc to stop.
";

/// Words to try under the emacs banner. Every chord here is in emacs's map.
const EMACS_SAMPLE: &str = "\
C-f and M-f walk, C-a and C-e go to the line's ends.
C-k takes the rest of a line, C-Space plants a mark.
Try C-s shape, then n for the next match.
";

/// Plain, in the box font shared by all three: P / L / A / I / N.
const PLAIN_BANNER: &str = r#"┏━┓╻  ┏━┓╻┏┓╻
┣━┛┃  ┣━┫┃┃┗┫
╹  ┗━╸╹ ╹╹╹ ╹"#;

/// Vim in the same box font: V / I / M.
const VIM_BANNER: &str = r#"╻ ╻╻┏┳┓
┃┏┛┃┃┃┃
┗┛ ╹╹ ╹"#;

/// Emacs, wider in the same box font: E / M / A / C / S.
const EMACS_BANNER: &str = r#"┏━╸┏┳┓┏━┓┏━╸┏━┓
┣╸ ┃┃┃┣━┫┃  ┗━┓
┗━╸╹ ╹╹ ╹┗━╸┗━┛"#;

/// Which editor answers the keys. F2 walks the three in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Plain,
    Vim,
    Emacs,
}

impl Style {
    /// The short name used in the header and the status line.
    pub fn name(self) -> &'static str {
        match self {
            Style::Plain => "plain",
            Style::Vim => "vim",
            Style::Emacs => "emacs",
        }
    }

    /// A banner drawn into the draft when this style is chosen. Each style
    /// has its own: the logo is the first thing that says an editor changed.
    pub fn banner(self) -> &'static str {
        match self {
            Style::Plain => PLAIN_BANNER,
            Style::Vim => VIM_BANNER,
            Style::Emacs => EMACS_BANNER,
        }
    }

    /// The words to practise on under this style's banner. They match the
    /// keys this style answers, so nothing suggests a chord that would fall
    /// through to plain typing.
    pub fn sample(self) -> &'static str {
        match self {
            Style::Plain => PLAIN_SAMPLE,
            Style::Vim => VIM_SAMPLE,
            Style::Emacs => EMACS_SAMPLE,
        }
    }

    /// The next style in the cycle. Every mode switch clears the draft, so
    /// a person always starts again on the banner's first blank line.
    pub fn next(self) -> Self {
        match self {
            Style::Plain => Style::Vim,
            Style::Vim => Style::Emacs,
            Style::Emacs => Style::Plain,
        }
    }
}

/// Where a vim `z` chord puts the caret's row on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CaretRow {
    Top,
    Middle,
    Bottom,
}

/// The whole playground. No terminal lives here.
pub struct App {
    buffer: Buffer,
    plain: Plain,
    vim: Vim,
    emacs: Emacs,
    killed: String,
    /// The shared system clipboard, injected so a story never forks a
    /// platform command. The playground has no image row, so only words
    /// cross this line (ADR 112).
    clipboard: Option<AnyClipboard>,
    style: Style,
    help: bool,
    notice: Option<String>,
    /// The terminal as the screen presents it: the real probe result, or a
    /// simulated tier chosen with `--tier` / F4.
    terminal: Terminal,
    /// The terminal the host actually probed.
    actual: Terminal,
    /// A support tier the user asked to see, overriding the probe only for
    /// display and help marking.
    simulated: Option<Support>,
    /// Whether the legacy notice preview is open (F5).
    notice_preview: bool,
    /// The columns the draft box was last drawn in. The pane draws through
    /// `&App`, so this is a cell; the next key reflows to it.
    draft_width: std::cell::Cell<usize>,
    /// The first drawn row of the draft the box shows. Paging is a host
    /// decision: the editors own the buffer, not a window into it (ADR 27).
    top: usize,
    /// The rows the box last had between its borders, including before the
    /// first draw so a story can page without a terminal.
    view_height: std::cell::Cell<usize>,
    /// A vim `z` waiting for `t`, `z` or `b`. The editor has no `z` verb, so
    /// the host can hold the prefix without hiding one of its keys.
    pending_z: bool,
    /// Where the last emacs `C-l` put the caret's row. Any other key drops
    /// the cycle and lets the view follow the caret again.
    recenter: Option<CaretRow>,
}

/// Build the draft for a style: banner, the words to practise on, then a
/// blank line for the caret. The caret is put after the hints so the first
/// key a person types goes on a fresh line below what they just read.
fn fresh(style: Style) -> (Buffer, String) {
    let logo = style.banner();
    let text = format!("{logo}\n{}", style.sample());
    let caret = text.chars().count();
    let mut buffer = Buffer::new(text);
    buffer.set_caret(caret);
    (buffer, String::new())
}

impl App {
    /// A fresh playground with no terminal information. Stories use this;
    /// the binary uses `with_terminal` with the name in the environment.
    pub fn new() -> Self {
        Self::with_terminal(Terminal::unknown())
    }

    /// A fresh playground for a terminal the host has already identified.
    pub fn with_terminal(terminal: Terminal) -> Self {
        let (buffer, killed) = fresh(Style::Plain);
        Self {
            buffer,
            plain: Plain::new(),
            vim: Vim::default(),
            emacs: Emacs::new(),
            killed,
            clipboard: None,
            style: Style::Plain,
            help: false,
            notice: None,
            terminal: terminal.clone(),
            actual: terminal,
            simulated: None,
            notice_preview: false,
            draft_width: std::cell::Cell::new(80),
            top: 0,
            view_height: std::cell::Cell::new(20),
            pending_z: false,
            recenter: None,
        }
    }

    /// Install the system clipboard. The binary installs the platform
    /// adapter; a story installs fixed words and sees every write.
    pub fn with_clipboard(mut self, clipboard: AnyClipboard) -> Self {
        self.clipboard = Some(clipboard);
        self
    }

    /// Take pasted text as text. There is no row or provider here, so a path
    /// stays a path and pixels stay outside: this playground is for keys.
    pub fn paste(&mut self, text: &str) {
        self.buffer.insert(text);
    }

    /// Before the live editor sees a paste key, let the shared clipboard
    /// answer it. Words go into that editor's own register and the key still
    /// lands, so vim's `p`/`P` and emacs's `C-y` keep their placement. A named
    /// register is left alone: it reads the editor's store by design.
    fn prepare_clipboard_paste(&mut self, command: Option<Command>) {
        let is_vim_paste = self.style == Style::Vim
            && matches!(command, Some(Command::Yank | Command::PasteBefore))
            && self.vim.query().is_none()
            && self.vim.pending().is_none()
            && self.vim.named_register().is_none();
        let is_emacs_y = self.style == Style::Emacs
            && self.emacs.query().is_none()
            && self.emacs.pending().is_none()
            && command == Some(Command::Yank);
        let is_plain_v = self.style == Style::Plain
            && self.plain.query().is_none()
            && command == Some(Command::Yank);
        if !is_vim_paste && !is_emacs_y && !is_plain_v {
            return;
        }
        let Some(board) = &self.clipboard else {
            return;
        };
        if let Some(words) = board.read_text() {
            if is_vim_paste {
                self.vim.feed_words(&words, words.ends_with('\n'));
            } else if is_emacs_y {
                if self.emacs.killed() != words {
                    self.emacs.feed_words(&words);
                }
            } else {
                // The plain field's `C-v` is an ordinary yank; filling its
                // kill string here lets one key paste what a person copied
                // outside the playground (ADR 112).
                self.killed = words;
            }
        }
    }

    /// Only the unnamed register belongs to the shared clipboard.
    fn yank_words(&self) -> &str {
        match self.style {
            Style::Plain => &self.killed,
            Style::Emacs => self.emacs.killed(),
            Style::Vim => self
                .vim
                .registers()
                .get(&'"')
                .and_then(Register::text)
                .unwrap_or_default(),
        }
    }

    /// The pinned editors expose no copy event. They replace the owned text
    /// even for identical copies, or append to it for consecutive Emacs kills.
    /// Compare only address and length across one dispatch, never dereference
    /// the old address or scan the contents on ordinary keys.
    fn yank_stamp(words: &str) -> (*const u8, usize) {
        (words.as_ptr(), words.len())
    }

    /// The columns the drawing pane gave the draft box, for the editors to
    /// reflow to on the next key. One pair is lost to the box's borders,
    /// another to the padding that keeps the text off those borders.
    pub fn set_draft_width(&self, width: usize) {
        self.draft_width.set(width.saturating_sub(4).max(1));
    }

    /// The columns both editors will reflow to on the next key.
    pub fn reflow_width(&self) -> usize {
        self.draft_width.get()
    }

    /// The rows the box can show, as measured by the last draw.
    pub fn view_height(&self) -> usize {
        self.view_height.get()
    }

    /// The first drawn row of the draft the box is showing.
    pub fn view_top(&self) -> usize {
        self.top
    }

    /// Set the page height from the box the screen drew. A story sets this
    /// directly; the binary gets it from the pane on every frame.
    pub fn set_view_height(&mut self, rows: usize) {
        self.view_height.set(rows.max(1));
        self.clamp_top();
    }

    /// How far the view can start before the end of the draft. Counting
    /// wrapped rows is the host's job: the editors only hold characters.
    pub fn max_top(&self) -> usize {
        view::visual_rows(self.buffer.text(), self.reflow_width())
            .saturating_sub(self.view_height.get())
    }

    fn clamp_top(&mut self) {
        self.top = self.top.min(self.max_top());
    }

    /// Move the window by drawn rows. A positive step reads later lines; a
    /// negative one reads back. The view stops at both ends of the draft.
    pub fn page(&mut self, rows: isize) {
        let next = (self.top as isize)
            .saturating_add(rows)
            .clamp(0, self.max_top() as isize);
        self.top = next as usize;
    }

    /// Read one page forward, using the height the screen last drew.
    pub fn page_down(&mut self) {
        let step = self.view_height.get() as isize;
        self.page(step);
    }

    /// Read one page back, using the height the screen last drew.
    pub fn page_up(&mut self) {
        let step = self.view_height.get() as isize;
        self.page(-step);
    }

    /// Bring the caret back into the window after an edit. Paging itself
    /// never does this: a person reading back must not be dragged to the
    /// caret until they write again.
    pub fn follow_caret(&mut self) {
        let row = view::caret_row(&self.buffer, self.reflow_width());
        let height = self.view_height.get();
        if row < self.top {
            self.top = row;
        } else if row >= self.top.saturating_add(height) {
            self.top = (row + 1).saturating_sub(height).min(self.max_top());
        }
        self.clamp_top();
    }

    /// Put the caret's drawn row at an edge of the window. Vim's `zz`, `zt`
    /// and `zb` move no characters: they are a host's view of the same draft.
    fn place_caret_row(&mut self, where_: CaretRow) {
        let row = view::caret_row(&self.buffer, self.reflow_width());
        let height = self.view_height.get();
        let start = match where_ {
            CaretRow::Top => row,
            CaretRow::Middle => row.saturating_sub(height / 2),
            CaretRow::Bottom => (row + 1).saturating_sub(height),
        };
        self.top = start.min(self.max_top());
    }

    /// A style's own paging key, answered here because no editor owns a
    /// screen. Returns true when the key was consumed.
    fn page_key(&mut self, key: Key) -> bool {
        let height = self.view_height.get() as isize;
        if self.style == Style::Vim
            && matches!(
                self.vim.mode(),
                Mode::Normal | Mode::Visual | Mode::VisualLine
            )
        {
            if self.pending_z {
                self.pending_z = false;
                let row = if bare(key, 'z') {
                    Some(CaretRow::Middle)
                } else if bare(key, 't') {
                    Some(CaretRow::Top)
                } else if bare(key, 'b') {
                    Some(CaretRow::Bottom)
                } else {
                    None
                };
                if let Some(row) = row {
                    self.place_caret_row(row);
                    self.notice = Some(String::from("caret row placed"));
                    return true;
                }
                self.notice = Some(String::from("z waits for z, t or b"));
                return true;
            }
            if bare(key, 'z') {
                self.pending_z = true;
                return true;
            }
            let step = if ctrl(key, 'f') {
                Some(height)
            } else if ctrl(key, 'b') {
                Some(-height)
            } else if ctrl(key, 'd') {
                Some((height / 2).max(1))
            } else if ctrl(key, 'u') {
                Some(-((height / 2).max(1)))
            } else if ctrl(key, 'e') {
                Some(1)
            } else if ctrl(key, 'y') {
                Some(-1)
            } else {
                None
            };
            if let Some(step) = step {
                self.page(step);
                self.notice = Some(String::from("draft scrolled"));
                return true;
            }
        }
        if self.style == Style::Emacs
            && self.emacs.query().is_none()
            && self.emacs.pending().is_none()
        {
            let step = if ctrl(key, 'v') {
                Some(height)
            } else if alt(key, 'v') {
                Some(-height)
            } else {
                None
            };
            if let Some(step) = step {
                self.page(step);
                self.notice = Some(String::from("draft scrolled"));
                return true;
            }
        }
        false
    }

    /// What width each editor currently holds, for a host that wants to
    /// check the two were told the same thing.
    pub fn editor_widths(&self) -> (usize, usize) {
        (self.vim.width(), self.emacs.width())
    }

    /// The terminal whose keys this playground has to live with.
    pub fn terminal(&self) -> &Terminal {
        &self.terminal
    }

    /// The host loop probed the terminal before entering the screen.
    pub fn set_terminal(&mut self, info: &Terminal) {
        self.actual = info.clone();
        self.refresh_terminal();
    }

    /// The host loop reports whether the enhanced flags went on.
    pub fn set_enhanced(&mut self, capable: bool) {
        let encoding = if capable {
            Encoding::Enhanced
        } else {
            Encoding::Plain
        };
        self.actual = Terminal::new(self.actual.name(), encoding);
        self.refresh_terminal();
    }

    fn refresh_terminal(&mut self) {
        self.terminal = match self.simulated {
            Some(Support::Full) => Terminal::new(self.actual.name(), Encoding::Enhanced),
            Some(Support::Degraded) => Terminal::new(self.actual.name(), Encoding::Plain),
            Some(Support::Legacy) => Terminal::unknown(),
            None => self.actual.clone(),
        };
    }

    /// Show a simulated support tier instead of the probed one.
    pub fn simulate(&mut self, support: Option<Support>) {
        self.simulated = support;
        self.refresh_terminal();
    }

    /// The tier the user is simulating, if any.
    pub fn simulated(&self) -> Option<Support> {
        self.simulated
    }

    /// F4: walk actual -> full -> degraded -> legacy -> actual.
    pub fn cycle_simulated_support(&mut self) {
        self.simulated = match self.simulated {
            None => Some(Support::Full),
            Some(Support::Full) => Some(Support::Degraded),
            Some(Support::Degraded) => Some(Support::Legacy),
            Some(Support::Legacy) => None,
        };
        self.refresh_terminal();
        self.notice = Some(format!(
            "simulated support: {}",
            support_name(self.terminal.support())
        ));
    }

    /// F5: show or hide the legacy notice this tier would print at launch.
    pub fn toggle_notice(&mut self) {
        self.notice_preview = !self.notice_preview;
    }

    pub fn notice_preview(&self) -> bool {
        self.notice_preview
    }

    /// The startup notice this terminal would get from `ground`.
    pub fn notice_message(&self) -> Option<String> {
        crate::terminal::notice(&self.terminal, crate::terminal::platform())
    }

    /// The text being edited, for the screen and for stories.
    /// The selection shape the live style draws: a block is rows and columns,
    /// not one linear range.
    pub fn selection_shape(&self) -> pearl_vim::SelectionShape {
        match self.style {
            Style::Vim => self.vim.selection_shape(&self.buffer),
            Style::Plain | Style::Emacs => match self.buffer.selection() {
                Some((from, to)) => pearl_vim::SelectionShape::Characters { from, to },
                None => pearl_vim::SelectionShape::None,
            },
        }
    }

    /// Every match of the live query, for the surface to draw.
    pub fn query_matches(&self) -> Vec<(usize, usize)> {
        match self.style {
            Style::Plain => Vec::new(),
            Style::Vim => self.vim.query_matches(&self.buffer),
            Style::Emacs => self.emacs.query_matches(&self.buffer),
        }
    }

    /// The matches the surface paints, including a confirmed search while
    /// highlighting is on.
    pub fn search_matches(&self) -> Vec<(usize, usize)> {
        match self.style {
            Style::Plain => Vec::new(),
            Style::Vim => self.vim.search_matches(&self.buffer),
            Style::Emacs => self.emacs.search_matches(&self.buffer),
        }
    }

    pub fn query_error(&self) -> Option<String> {
        match self.style {
            Style::Plain => None,
            Style::Vim => self.vim.query_error(),
            Style::Emacs => self.emacs.query_error(),
        }
    }

    /// The half-typed Ex line or rectangle prompt, for the status row.
    pub fn line_input(&self) -> Option<String> {
        match self.style {
            Style::Vim => self.vim.ex_input(),
            Style::Emacs => self.emacs.rect_input(),
            Style::Plain => None,
        }
    }

    pub fn buffer(&self) -> &Buffer {
        &self.buffer
    }

    /// Which editor is answering keys now.
    pub fn style(&self) -> Style {
        self.style
    }

    /// Whether the key list is showing.
    pub fn help(&self) -> bool {
        self.help
    }

    /// The shape the terminal's caret wears. Vim names one for each of its
    /// modes; plain and emacs write all the time and keep a bar. A host
    /// that draws no real cursor never asks.
    pub fn caret_shape(&self) -> CursorShape {
        match self.style {
            Style::Vim => self.vim.cursor_shape(),
            Style::Plain | Style::Emacs => CursorShape::Bar,
        }
    }

    /// The last thing the host did, shown under the draft.
    pub fn notice(&self) -> Option<&str> {
        self.notice.as_deref()
    }

    /// The plain field, so a screen can draw its question.
    pub fn plain(&self) -> &Plain {
        &self.plain
    }

    /// The vim editor, so a screen can draw its mode and pending key.
    pub fn vim(&self) -> &Vim {
        &self.vim
    }

    /// The emacs editor, so a screen can draw its query and kill ring.
    pub fn emacs(&self) -> &Emacs {
        &self.emacs
    }

    /// The plain field's kill string, kept across two keypresses.
    pub fn killed(&self) -> &str {
        &self.killed
    }

    /// Move to the next style. The screen is cleared by rebuilding the
    /// draft: a new banner, a caret under it, no words from the last style.
    pub fn toggle_style(&mut self) {
        self.style = self.style.next();
        let (buffer, killed) = fresh(self.style);
        self.buffer = buffer;
        self.killed = killed;
        self.plain = Plain::new();
        self.vim = Vim::default();
        self.emacs = Emacs::new();
        self.top = 0;
        self.pending_z = false;
        self.recenter = None;
        self.notice = Some(format!("{} keys", self.style.name()));
    }

    /// Show or hide the key list. Closing it keeps the draft as it was.
    pub fn toggle_help(&mut self) {
        self.help = !self.help;
    }

    /// Put the banner and sample back in the live style. Nothing here is
    /// saved anywhere, so a playground is safe to make a mess of.
    pub fn reset(&mut self) {
        let (buffer, killed) = fresh(self.style);
        self.buffer = buffer;
        self.killed = killed;
        self.plain = Plain::new();
        self.vim = Vim::default();
        self.emacs = Emacs::new();
        self.top = 0;
        self.pending_z = false;
        self.recenter = None;
        self.notice = Some(String::from("draft reset"));
    }

    /// The table the live style uses. Vim changes its table with its mode;
    /// plain and emacs have one each.
    pub fn map(&self) -> pearl_text::KeyMap {
        match self.style {
            Style::Plain => pearl_text::plain(),
            Style::Vim => match self.vim.mode() {
                Mode::Insert => pearl_vim::insert(),
                Mode::Normal | Mode::Visual | Mode::VisualLine => pearl_vim::normal(),
                _ => pearl_vim::normal(),
            },
            Style::Emacs => pearl_emacs::map(),
        }
    }

    /// Hand one key to the live style. A host command is only reported:
    /// there is no task to submit and no form to leave in a playground.
    pub fn press(&mut self, key: Key) -> Outcome {
        // A page key moves the host's window, not the editors' buffer. It is
        // consumed here so the same letter can still mean something to a
        // style that never asked to scroll.
        if self.page_key(key) {
            self.recenter = None;
            return Outcome::Handled;
        }
        let map = self.map();
        let command = map.on(key);
        self.prepare_clipboard_paste(command);
        // Snapshot after feeding external words so a paste never echoes them.
        let before = self
            .clipboard
            .as_ref()
            .map(|_| Self::yank_stamp(self.yank_words()));
        let width = self.draft_width.get();
        self.vim.set_width(width);
        self.emacs.set_width(width);
        // Plain can reuse its clipboard allocation even on identical copies.
        let copy_selection = self.style == Style::Plain
            && self.plain.query().is_none()
            && self.buffer.selection().is_some()
            && matches!(
                command,
                Some(Command::CopySelection | Command::KillSelection)
            );
        let mut outcome = match self.style {
            Style::Plain => self
                .plain
                .handle(key, &mut self.buffer, &map, &mut self.killed),
            Style::Vim => self.vim.handle(key, &mut self.buffer, &map),
            Style::Emacs => self.emacs.handle(key, &mut self.buffer, &map),
        };
        // None of the three libraries binds Enter to a line break. The
        // playground is a text field, so the host picks the key up when the
        // live editor leaves it alone.
        if outcome == Outcome::Ignored && key.code == Code::Enter {
            self.buffer.insert("\n");
            outcome = Outcome::Handled;
        }
        // A key that wrote or moved the caret owns the window again. Without
        // this, Enter on the last visible row lands on a row nobody can see.
        self.follow_caret();
        match &outcome {
            // The editor named the key; the box has the rows. One key walks
            // the caret's row from the middle to the top and bottom, and a
            // different key hands the view back to the caret.
            Outcome::Host(Command::Recenter) => {
                self.recenter = Some(match self.recenter {
                    None | Some(CaretRow::Bottom) => CaretRow::Middle,
                    Some(CaretRow::Middle) => CaretRow::Top,
                    Some(CaretRow::Top) => CaretRow::Bottom,
                });
                self.place_caret_row(self.recenter.expect("a placement"));
                self.notice = Some(String::from("caret row placed"));
            }
            _ => {
                self.recenter = None;
                if let Outcome::Host(command) = &outcome {
                    self.notice = Some(host_note(*command));
                }
            }
        }
        if let (Some(board), Some(before)) = (&self.clipboard, before) {
            let words = self.yank_words();
            if !words.is_empty() && (copy_selection || before != Self::yank_stamp(words)) {
                board.write_text(words);
            }
        }
        outcome
    }

    /// A one-line description of the live style. Vim names its mode and its
    /// pending key; emacs names a recording; both name a query being typed.
    pub fn status(&self) -> String {
        let editor = match self.style {
            Style::Plain => String::from("plain field"),
            Style::Vim => match self.vim.mode() {
                Mode::Normal => String::from("normal"),
                Mode::Insert => String::from("insert"),
                Mode::Visual => String::from("visual"),
                Mode::VisualLine => String::from("visual line"),
                _ => String::from("mode"),
            },
            Style::Emacs => String::from("emacs"),
        };
        let detail = match self.style {
            Style::Plain => String::new(),
            Style::Vim => {
                if let Some(line) = self.line_input() {
                    format!(" · {line}")
                } else if let Some(completion) = self.vim.completion_says() {
                    format!(" · {completion}")
                } else if self.pending_z {
                    String::from(" · pending z")
                } else {
                    self.vim
                        .pending()
                        .map(|key| format!(" · pending {key}"))
                        .unwrap_or_default()
                }
            }
            Style::Emacs => self
                .emacs
                .recording()
                .map(|key| format!(" · recording {key}"))
                .or_else(|| self.line_input().map(|line| format!(" · {line}")))
                .unwrap_or_default(),
        };
        let query = match self.style {
            Style::Plain => self.plain.query(),
            Style::Vim => self.vim.query(),
            Style::Emacs => self.emacs.query(),
        };
        let query = match query {
            Some(query) => {
                let mut said = match query.replacement() {
                    Some(replacement) => {
                        format!(" · {} {}/{}", query.prompt(), query.text(), replacement)
                    }
                    None => format!(" · {} {}", query.prompt(), query.text()),
                };
                if !query.flags().is_empty() {
                    said.push('/');
                    said.push_str(query.flags());
                }
                let matches = self.query_matches();
                if !matches.is_empty() {
                    let at = self
                        .buffer
                        .selection()
                        .map(|(from, _)| from)
                        .unwrap_or(self.buffer.caret());
                    let index = matches
                        .iter()
                        .position(|(from, _)| *from == at)
                        .map(|found| found + 1)
                        .unwrap_or(1);
                    said.push_str(&format!(" [{index}/{}]", matches.len()));
                }
                if self.query_error().is_some() {
                    said.push_str(" (bad pattern)");
                }
                said
            }
            None => match self.query_error() {
                Some(_) => String::from(" · (bad pattern)"),
                None => String::new(),
            },
        };
        // The host names the keys it took for its own view. Keeping them
        // here leaves F1 as the editor's own key list, unchanged.
        let page = match self.style {
            Style::Plain => " · PgUp|PgDn page",
            Style::Vim => " · C-f|C-b page",
            Style::Emacs => " · C-v|M-v page · C-l place",
        };
        format!("{} · {editor}{detail}{query}{page}", self.style.name())
    }

    /// How many drawn rows the banner takes.
    pub fn banner_rows(&self) -> usize {
        self.style.banner().lines().count()
    }

    /// How many drawn rows the practice hints take, between banner and caret.
    pub fn hint_rows(&self) -> usize {
        self.style.sample().lines().count()
    }

    /// One marked line naming the terminal, its key encoding and support tier.
    ///
    /// Every style shows the same line: the identity of the terminal is a
    /// fact about the screen, not about which editor is answering.
    pub fn advice(&self) -> Vec<String> {
        vec![format!(
            "terminal: {}   encoding: {}   support: {}",
            self.terminal.name(),
            match self.terminal.encoding() {
                Encoding::Plain => "plain",
                Encoding::Enhanced => "enhanced",
            },
            support_name(self.terminal.support()),
        )]
    }

    /// A per-row note for the keys the terminal folds, empty on a full
    /// terminal. Derived from the support tier, never a hardcoded line list.
    pub fn key_marks(&self) -> Vec<Option<&'static str>> {
        let support = self.terminal.support();
        self.keys()
            .into_iter()
            .map(|(keys, _)| folded_note(keys, support))
            .collect()
    }

    /// The keys the live style answers, in the order a hand meets them.
    pub fn keys(&self) -> Vec<(&'static str, &'static str)> {
        let mut rows = match self.style {
            Style::Plain => pearl_text::plain_help(),
            Style::Vim => pearl_vim::help(),
            Style::Emacs => pearl_emacs::help(),
        };
        // In this playground C-v belongs to the host's page, while C-y is
        // still the editor's yank. Say so instead of printing a key that
        // would do something else.
        if self.style == Style::Emacs {
            rows = rows
                .into_iter()
                .map(|(keys, meaning)| {
                    if keys == "C-c|C-S-x|C-v" {
                        ("C-c|C-S-x|C-y", meaning)
                    } else {
                        (keys, meaning)
                    }
                })
                .collect();
        }
        // Host page keys live on the status line, not here: F1 is the
        // editor's own list, and adding rows pushes its fixed page off a
        // small terminal. The status line is the host's place to speak.
        rows
    }
}

fn support_name(support: Support) -> &'static str {
    match support {
        Support::Full => "full",
        Support::Degraded => "degraded",
        Support::Legacy => "legacy",
    }
}

/// What a key folded by the plain encoding arrives as instead.
fn folded_as(token: &str) -> Option<&'static str> {
    Some(match token {
        "C-i" => "→ 与 Tab 同字节",
        "C-m" | "C-j" => "→ 与 Enter 同字节",
        "C-h" => "→ 与 Backspace 同字节",
        "C-[" => "→ 与 Esc 同字节",
        "C-@" => "→ 与 C-Space 同字节（NUL）",
        "C-?" => "→ 与 Backspace 同字节",
        _ => return None,
    })
}

/// What a folded key arrives as on a terminal without the enhanced encoding.
fn folded_note(keys: &str, support: Support) -> Option<&'static str> {
    if support == Support::Full {
        return None;
    }
    keys.split(|c: char| c == '|' || c.is_whitespace())
        .filter(|token| !token.is_empty())
        .find_map(folded_as)
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

/// A bare letter: no control, alt or shift folded into it.
fn bare(key: Key, c: char) -> bool {
    key.code == Code::Char(c) && !key.ctrl && !key.alt && !key.shift
}

/// One control chord, with neither Alt nor Shift riding on it.
fn ctrl(key: Key, c: char) -> bool {
    key.code == Code::Char(c) && key.ctrl && !key.alt && !key.shift
}

/// One alt chord, with neither Ctrl nor Shift riding on it.
fn alt(key: Key, c: char) -> bool {
    key.code == Code::Char(c) && key.alt && !key.ctrl && !key.shift
}

/// What a host-owned command would have done. The playground does not carry
/// it out, but saying so makes it clear the key reached an editor.
fn host_note(command: Command) -> String {
    match command {
        Command::Submit => String::from("host: submit"),
        Command::Leave => String::from("host: leave the draft"),
        Command::Cancel => String::from("host: cancel"),
        _ => String::from("host command"),
    }
}
