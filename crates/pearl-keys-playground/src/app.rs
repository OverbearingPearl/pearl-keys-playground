//! app --- The playground's state: one buffer, three editors, and a host's
//! decisions about style, help and the keys a terminal owns.
//!
//! This crate is a host, not an editor. `pearl-text`, `pearl-vim` and
//! `pearl-emacs` decide what a key means; this module feeds them that key
//! and keeps the state a screen needs to draw -- which style is live,
//! whether the help page is up, and what the last host command was. The
//! terminal itself is in `main`; everything here can be driven by a story
//! without one.

use crate::terminal::Terminal;
use pearl_clipboard::AnyClipboard;
use pearl_emacs::Emacs;
use pearl_text::{Buffer, Code, Command, Encoding, Key, Outcome, Plain};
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
    terminal: Terminal,
    /// The columns the draft box was last drawn in. The pane draws through
    /// `&App`, so this is a cell; the next key reflows to it.
    draft_width: std::cell::Cell<usize>,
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
    /// the binary uses `with_terminal` after its startup probe.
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
            terminal,
            draft_width: std::cell::Cell::new(80),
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

    /// What width each editor currently holds, for a host that wants to
    /// check the two were told the same thing.
    pub fn editor_widths(&self) -> (usize, usize) {
        (self.vim.width(), self.emacs.width())
    }

    /// The terminal whose keys this playground has to live with.
    pub fn terminal(&self) -> &Terminal {
        &self.terminal
    }

    /// The text being edited, for the screen and for stories.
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
        if let Outcome::Host(command) = &outcome {
            self.notice = Some(host_note(*command));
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
            Style::Vim => self
                .vim
                .pending()
                .map(|key| format!(" · pending {key}"))
                .unwrap_or_default(),
            Style::Emacs => self
                .emacs
                .recording()
                .map(|key| format!(" · recording {key}"))
                .unwrap_or_default(),
        };
        let query = match self.style {
            Style::Plain => self.plain.query(),
            Style::Vim => self.vim.query(),
            Style::Emacs => self.emacs.query(),
        };
        let query = match query {
            Some(query) => match query.replacement() {
                Some(replacement) => {
                    format!(" · {} {}/{}", query.prompt(), query.text(), replacement)
                }
                None => format!(" · {} {}", query.prompt(), query.text()),
            },
            None => String::new(),
        };
        format!("{} · {editor}{detail}{query}", self.style.name())
    }

    /// How many drawn rows the banner takes.
    pub fn banner_rows(&self) -> usize {
        self.style.banner().lines().count()
    }

    /// How many drawn rows the practice hints take, between banner and caret.
    pub fn hint_rows(&self) -> usize {
        self.style.sample().lines().count()
    }

    /// One marked line naming the terminal and its key encoding.
    ///
    /// Every style shows the same line: the identity of the terminal is a
    /// fact about the screen, not about which editor is answering. A mark
    /// opens the line so the eye reads it as a note, never as a draft row.
    pub fn advice(&self) -> Vec<String> {
        vec![format!(
            "› {} · {} keys",
            self.terminal.name(),
            match self.terminal.encoding() {
                Encoding::Plain => "plain",
                Encoding::Enhanced => "enhanced",
            }
        )]
    }

    /// The keys the live style answers, in the order a hand meets them.
    pub fn keys(&self) -> Vec<(&'static str, &'static str)> {
        match self.style {
            Style::Plain => pearl_text::plain_help(),
            Style::Vim => pearl_vim::help(),
            Style::Emacs => pearl_emacs::help(),
        }
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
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
