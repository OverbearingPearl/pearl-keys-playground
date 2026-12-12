# Terminal support

At startup the playground sends three short queries to the tty: XTVERSION for
the terminal's name, the kitty keyboard flags for its key encoding, and a
device-attribute query as a fence. It reads the answers before starting
crossterm's event thread, so a terminal that stays silent costs 600 ms and
nothing else. `TERM_PROGRAM` is the fallback for the name.

A terminal that answers the keyboard query gets the kitty protocol, including
alternate-key reports; Ghostty, kitty and WezTerm land here. macOS Terminal.app
does not answer, so the plain encoding is used.

Raw mode clears `IXON`, which means `C-s` and `C-r` still reach emacs there;
the old claim that XOFF eats them was wrong. What actually fails on Terminal.app
is `M-f`/`M-b`/`M-d`: Option types an accent unless *Use Option as Meta key* is
on. Emacs also loses `C-Space` to NUL on the plain encoding.

The advice line under each banner names the terminal and its key encoding, then
says which of these apply to the live style. It is state about the terminal, not
part of the draft, so no key can edit it.
