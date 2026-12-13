# pearl-keys-playground

Try the keys of `pearl-vim` and `pearl-emacs` in a live terminal, without
building a product around them.

```sh
cargo install pearl-keys-playground
pearl-keys
```

`pearl-keys --version` (or `-V`) prints the version and leaves without opening
a terminal.

It opens on a plain text field. `F2` walks plain → vim → emacs → plain, clearing
the screen and drawing that style's own ASCII banner with the caret on the blank
line under it. Type in plain, press `Esc` and move with `h/j/k/l` in vim, or try
`C-f`, `C-k`, `C-y` and `C-s` in emacs. Nothing is written to disk.

`F1` toggles the key list, `F3` resets the draft, `Ctrl-Q` leaves. The status
line names the style and, in vim, the live mode; an advice line under the box
says which keys this terminal cannot deliver and why.

```sh
make lint     # the check suite shared by the family, in ci/
make test     # the gwt stories in crates/*/tests/
```

`ci/` is a subtree of `ci-rust`; `config/ci.toml` is this repository's own
policy.

## Details

| Document | What it holds |
|----------|---------------|
| [docs/styles.md](docs/styles.md) | The three banners, host keys, caret and status |
| [docs/terminals.md](docs/terminals.md) | Startup probe, keyboard encodings, unavailable keys |

## In the family

- **Built on:** [pearl-text](https://github.com/OverbearingPearl/pearl-text),
  [pearl-vim](https://github.com/OverbearingPearl/pearl-vim),
  [pearl-emacs](https://github.com/OverbearingPearl/pearl-emacs), and
  [pearl-gwt](https://github.com/OverbearingPearl/pearl-gwt) for its stories.
- **Used by:** nobody — it is the end a person tries first.

See [the family map](https://github.com/OverbearingPearl/pearl-agent#the-family)
for the whole set.
