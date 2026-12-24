# Terminal support

The probe belongs to the shared host loop (`pearl_tui::run`), which asks the
tty before borrowing it: `probe()` sends XTVERSION for the terminal's name, the
kitty keyboard flags for its key encoding, and a device-attribute query as a
fence. `ground()` shows the legacy notice before `Screen::enter`, where Enter
can still be read as a line; raw mode and the alternate screen come only after
that. The probe result reaches the playground through `Host::terminal`. A
terminal that stays silent costs 600 ms and nothing else.

A terminal that answers the keyboard query gets the kitty protocol, including
alternate-key reports; Ghostty, kitty and WezTerm land here. macOS Terminal.app
does not answer, so the plain encoding is used.

Raw mode clears `IXON`, which means `C-s` and `C-r` still reach emacs there;
the old claim that XOFF eats them was wrong. What actually fails on Terminal.app
is `M-f`/`M-b`/`M-d`: Option types an accent unless *Use Option as Meta key* is
on. Emacs also loses `C-Space` to NUL on the plain encoding.

The advice line under each banner names the terminal, its key encoding and
its support tier (`full`, `degraded` or `legacy`), and the key list marks the
keys a degraded terminal folds (`C-i → 与 Tab 同字节`, and so on). `F4` cycles a
simulated tier on any machine, `--tier` starts on one, and `F5` shows the
legacy notice as `ground()` would print it. The line is state about the
terminal, not part of the draft, so no key can edit it.
