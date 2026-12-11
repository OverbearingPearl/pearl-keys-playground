# pearl-keys-playground

A terminal to try the keys of `pearl-vim` and `pearl-emacs` without building
a product around them. Both editors are state machines over `pearl-text`'s
buffer; this crate is the host that gives them a screen, a shared draft and
four keys of its own.

```
cargo install pearl-keys-playground
pearl-keys
```

`pearl-keys` opens a sample draft in vim's Insert mode. Type, press `Esc`,
move with `h/j/k/l`, search with `/`, switch to emacs with `F2` and try
`C-f`, `C-k`, `C-y` and `C-s`. Nothing is written to disk; `F3` puts the
sample back.

| Key | Meaning |
| --- | --- |
| `F1` | show or hide the key list for the live style |
| `F2` | switch between vim and emacs, keeping the words |
| `F3` | reset the draft and both editors |
| `Ctrl-Q` | leave |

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
editor, that switching styles keeps the draft, that host keys stay out of
it, and that the caret can be seen. The editors' own stories live in their
repositories.

## Keyboard support

Emacs binds incremental search to `C-s` and `C-r`; a plain terminal spends
those on flow control before an editor sees them. At startup the playground
asks for the keyboard protocol that tells them apart. Terminals that answer
yes (kitty, WezTerm, recent foot and others) get a working search; on the
rest every key except `C-s`/`C-r` still works, and `unreachable()` in each
editor names the gap.

## Building

```
make lint     # the check suite shared by the family, in ci/
make test     # the gwt stories in crates/*/tests/
```

`ci/` is a subtree of `ci-rust`; a change to the suite is made there and
pulled in with `git subtree pull --prefix=ci ... main --squash`.
`config/ci.toml` is this repository's own policy.
