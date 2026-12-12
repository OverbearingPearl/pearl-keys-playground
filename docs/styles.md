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
| `Ctrl-Q` | leave |

Every other key goes to the live editor. The status line names the style, vim's
mode, a pending key, a recording, and a search or substitution while one is
being typed. The caret is drawn in reverse video; a mark is underlined.
Enter breaks the line in every style; where an editor claims Enter for its own
command, that command wins.
