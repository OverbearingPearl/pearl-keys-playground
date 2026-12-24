# pearl-keys-playground

A terminal to try the keys of `pearl-vim` and `pearl-emacs` without building
a product around them. Both editors are state machines over `pearl-text`'s
buffer; this crate is the host that gives them a screen, a shared draft and
four keys of its own.

```
cargo install pearl-keys-playground
pearl-keys
```

`pearl-keys --version` (or `-V`) prints the version and leaves without opening
a terminal.

`pearl-keys` opens on a plain text field. `F2` walks plain → vim → emacs →
plain; each switch clears the screen and writes that style's own ASCII
banner into the draft, with the caret on the blank line directly underneath.
Type in plain, press `Esc` and move with `h/j/k/l` in vim, or try `C-f`,
`C-k`, `C-y` and `C-s` in emacs. Nothing is written to disk; `F3` puts the
banner back.

The three banners are deliberately different. If switching only changed the
status line, the difference between the editors would be something you had
to read; a new logo on a cleared screen makes the change something you see.
All three are drawn in the same box font, each spelling its own name; emacs
takes the most room. Below the logo come that style's practice words, then
the caret on a fresh blank line. The hints and the logo are tinted or grey so
neither reads as something to type over.

One advice line sits below the editing box, just above the status line, in
the same colour as the status: both report the state of this terminal. It
names the terminal and its key encoding, stays fixed as the draft grows, and
is the same in all three styles: a terminal's identity does not change when
the editor does. It is not part of the draft, so nothing typed can edit it.
Enter breaks the line in every style; where an editor claims Enter for its
own command, that command wins.

| Key | Meaning |
| --- | --- |
| `F1` | show or hide the key list for the live style |
| `F2` | next style: plain → vim → emacs → plain, with a clean draft |
| `F3` | reset the draft and all three editors |
| `Ctrl-Q` | leave |

The terminal's paste puts words into the draft in every style. Vim's `p`/`P`
and emacs's `C-y` also read the same system clipboard, through each editor's
own register, and a yank made inside the playground is mirrored back out. A
named vim register still reads only vim's store. There is no image row here,
so the playground moves words only; use PEARL itself to attach a screenshot.

Every other key goes to the live editor. The status line names the style,
vim's mode, a pending key, a recording, and a search or substitution while
one is being typed. The caret is drawn in reverse video; a mark is
underlined.

## Why a separate crate

The editors are libraries: they decide what a key means and how a buffer
changes, and they leave the terminal to whoever drives them. Putting a
binary in either library would make every consumer of that library compile
a terminal stack it never uses. This crate owns that stack instead, and
depends on all three libraries as a host should.

The `gwt!` stories here cover the host half -- which key reaches which
editor, that switching styles clears the draft and draws the right banner,
that the caret lands under it, that host keys stay out of the buffer, and
that the caret can be seen. The editors' own stories live in their
repositories.

## Keyboard support

The playground never asks the tty itself: a query before raw mode is on is
echoed onto the screen and its read waits for a newline. The shared host loop
(`pearl_tui::run`) probes once raw mode is on, after the alternate screen, and
reports the encoding through `Host::enhanced`; the name comes from
`TERM_PROGRAM`. The advice line under each banner shows both.

A terminal that answers the keyboard query gets the kitty protocol, including
alternate-key reports; Ghostty, kitty and WezTerm land here. macOS
Terminal.app does not answer, so the plain encoding is used. Raw mode clears
`IXON`, which means `C-s` and `C-r` still reach emacs there -- the old claim
that XOFF eats them was wrong. What actually fails on Terminal.app is
`M-f`/`M-b`/`M-d`: Option types an accent unless *Use Option as Meta key* is
on. Emacs also loses `C-Space` to NUL on the plain encoding. The line under
each banner says exactly which of these apply to the live style.

## Building

```
make lint     # the check suite shared by the family, in ci/
make test     # the gwt stories in crates/*/tests/
```

`ci/` is a subtree of `ci-rust`; a change to the suite is made there and
pulled in with `git subtree pull --prefix=ci ... main --squash`.
`config/ci.toml` is this repository's own policy.

## In the family

- **Built on:** [pearl-text](https://crates.io/crates/pearl-text),
  [pearl-vim](https://crates.io/crates/pearl-vim),
  [pearl-emacs](https://crates.io/crates/pearl-emacs),
  [pearl-clipboard](https://crates.io/crates/pearl-clipboard),
  [pearl-terminal](https://crates.io/crates/pearl-terminal),
  [pearl-tui](https://crates.io/crates/pearl-tui), and
  [pearl-gwt](https://crates.io/crates/pearl-gwt) for its stories.
- **Used by:** nobody -- it is the end a person tries first.

See [the family map](https://github.com/OverbearingPearl/pearl-agent#the-family) for the whole set.
