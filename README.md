<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme-header-dark.svg">
    <img src="docs/assets/readme-header-light.svg" alt="pearl-keys-playground — plain, vim and emacs in a live terminal" width="640">
  </picture>
</p>

<p align="center">
  <a href="https://crates.io/crates/pearl-keys-playground"><img alt="crates.io" src="https://img.shields.io/crates/v/pearl-keys-playground?style=for-the-badge&logo=rust&labelColor=0B0B0C&color=0E9FD8"></a>
  <a href="https://github.com/OverbearingPearl/pearl-keys-playground/releases"><img alt="release" src="https://img.shields.io/github/v/release/OverbearingPearl/pearl-keys-playground?style=for-the-badge&label=release&labelColor=0B0B0C&color=FF8A2A"></a>
  <a href="https://github.com/OverbearingPearl/pearl-agent"><img alt="PEARL family" src="https://img.shields.io/badge/family-PEARL-3A78FF?style=for-the-badge&labelColor=0B0B0C"></a>
  <a href="docs/styles.md"><img alt="styles" src="https://img.shields.io/badge/docs-styles-FF8A2A?style=for-the-badge&labelColor=0B0B0C"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-3A78FF?style=for-the-badge&labelColor=0B0B0C"></a>
  <a href="Cargo.toml"><img alt="Rust 1.101+" src="https://img.shields.io/badge/rust-1.101%2B-D43DD0?style=for-the-badge&logo=rust&logoColor=white&labelColor=0B0B0C"></a>
</p>

<p align="center"><b>English</b> · <a href="README.zh-CN.md">简体中文</a></p>

# pearl-keys-playground

Try the keys of `pearl-vim` and `pearl-emacs` in a live terminal, without
building a product around them.

```sh
cargo install pearl-keys-playground
pearl-keys
```

`pearl-keys --version` (or `-V`) prints the version and leaves without opening
a terminal. `pearl-keys --tier full|degraded|legacy` starts on a simulated
support tier.

## What it is

It opens on a plain text field. `F2` walks plain → vim → emacs → plain, clearing
the screen and drawing that style's own ASCII banner with the caret on the blank
line under it. Type in plain, press `Esc` and move with `h/j/k/l` in vim, or try
`C-f`, `C-k`, `C-y` and `C-s` in emacs. Nothing is written to disk.

`F1` toggles the key list, `F3` resets the draft, `F4` cycles a simulated support
tier (actual → full → degraded → legacy → actual), `F5` shows the notice the
legacy tier would print at launch, and `Ctrl-Q` leaves. A draft
taller than the box scrolls by the live style's own keys: `PgUp`/`PgDn` in
plain, `C-b`/`C-f` (and `C-u`/`C-d`, `C-y`/`C-e`, `zz`/`zt`/`zb`) in vim,
`M-v`/`C-v` in emacs. Paging belongs to the host, so `C-v` pages in this
playground's emacs while `C-y` still yanks; the editor crate itself keeps
`C-v` as paste. The caret follows an edit, so `Enter` on the last visible row
opens a line you can still see. Emacs's `C-l` cycles the caret's row through
the middle, top and bottom of the box; `C-u` with digits repeats the next
editing command.

The status line names the style, the live mode and the page keys; an advice
line under the box names the terminal, its key encoding and support tier, and
the key list marks the keys a degraded terminal folds.

| Key | Meaning |
|---|---|
| `F1` | show or hide the key list for the live style |
| `F2` | next style: plain → vim → emacs → plain, with a clean draft |
| `F3` | reset the draft and all three editors |
| `F4` | simulate the next terminal support tier: actual → full → degraded → legacy → actual |
| `F5` | show or hide the legacy startup notice |
| `Ctrl-Q` | leave |

## Why a separate crate

The editors are libraries: they decide what a key means and how a buffer
changes, and they leave the terminal to whoever drives them. This crate is the
host that gives them a screen, a shared draft and six keys of its own; a
binary in either editor library would make every consumer compile a terminal
stack it never uses.

## In the family

- **Built on:** [`pearl-text`](https://github.com/OverbearingPearl/pearl-text),
  [`pearl-vim`](https://github.com/OverbearingPearl/pearl-vim),
  [`pearl-emacs`](https://github.com/OverbearingPearl/pearl-emacs),
  [`pearl-clipboard`](https://github.com/OverbearingPearl/pearl-clipboard),
  [`pearl-terminal`](https://github.com/OverbearingPearl/pearl-terminal),
  [`pearl-tui`](https://github.com/OverbearingPearl/pearl-tui), and
  [`pearl-gwt`](https://github.com/OverbearingPearl/pearl-gwt) for its stories.
- **Used by:** nobody — it is the end a person tries first.

See [the family map](https://github.com/OverbearingPearl/pearl-agent#the-family)
for the whole set.

## Docs

| Document | What it holds |
|----------|---------------|
| [docs/styles.md](docs/styles.md) | The three banners, host keys, caret and status |
| [docs/terminals.md](docs/terminals.md) | Startup probe, keyboard encodings, unavailable keys |

## Building

```sh
make lint     # the check suite shared by the family, in ci/
make test     # the gwt stories in crates/*/tests/
```

`ci/` is a subtree of `ci-rust`; `config/ci.toml` is this repository's own
policy.

## License

MIT
