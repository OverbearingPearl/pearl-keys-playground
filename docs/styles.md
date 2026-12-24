# Styles and banners

`F2` walks plain → vim → emacs → plain. Each switch clears the screen, writes
that style's own ASCII banner into the draft, and leaves the caret on the blank
line directly underneath. `F3` puts the banner back without changing style.

The three banners are deliberately different. If switching only changed the
status line, the difference between the editors would be something you had to
read; a new logo on a cleared screen makes the change something you see. All
three are drawn in the same box font, each spelling its own name; emacs takes
the most room. Below the logo come that style's practice words, then the caret
on a fresh blank line. The hints and the logo are tinted or grey so neither
reads as something to type over.

| Key | Meaning |
| --- | --- |
| `F1` | show or hide the key list for the live style |
| `F2` | next style, with a clean draft |
| `F3` | reset the draft and all three editors |
| `F4` | cycle a simulated support tier: actual → full → degraded → legacy → actual |
| `F5` | show or hide the legacy startup notice |
| `Ctrl-Q` | leave |

## Reading a draft taller than the box

Scrolling is the host's job; none of the three editors owns a screen. The
page keys follow the hand's style:

| Style | Page back | Page forward | Other view keys |
| --- | --- | --- | --- |
| plain | `PgUp` | `PgDn` | — |
| vim | `C-b` | `C-f` | `C-u`/`C-d` half page, `C-y`/`C-e` one row, `zz`/`zt`/`zb` place the caret's row, `PgUp`/`PgDn` page |
| emacs | `M-v` | `C-v` | `PgUp`/`PgDn` page, `C-l` place the caret's row |

Paging moves the view, not the caret; the next key that writes or moves the
caret brings it back into sight. That is why `Enter` on the last visible row
still shows a new line: the window follows the caret. The status line names
each style's page keys, and `F1` stays the editor's own key list. In emacs
`C-v` pages this playground, so paste is `C-y` here; `pearl-emacs` itself still
binds `C-v` to yank.

Emacs's `C-l` is the one view key the editor names itself: `pearl-emacs`
returns `Command::Recenter` without touching the words. The first press puts
the caret's row in the middle, the next at the top, the next at the bottom,
and any other key hands the view back to the caret. Its numeric argument —
`C-u` alone for four, repeated `C-u` to multiply, or digits to say the count —
still belongs to the editor and repeats the next command, not the view.

Emacs's `M-<` and `M->` go to the start and end of the draft; with a numeric
argument they take a fraction of the draft instead (`C-u M->` stops six tenths
in, `C-u 1 M->` at nine tenths).

Every other key goes to the live editor. The status line names the style, vim's
mode, a pending key, a recording, and a search or substitution while one is
being typed. The caret is drawn in reverse video; a mark is underlined.
Enter breaks the line in every style; where an editor claims Enter for its own
command, that command wins.
