# Trial: a chat drawn in a terminal, two ways

Used by the [terminal](../../intent/terminal/terminal-design.md) design. One Linux machine, Python 3, tmux 3.4 and
xterm.js, 2026-12-25. Written by hand, to learn, not to keep.

`app.py` is a made-up chat: 30 finished rows come one after another while a box of four lines is drawn 150 times.
`look.mjs` runs it at 100 columns, then the same while the window goes to 60, 44 and back to 100 columns, and
counts what is left at the end. Run with `npm i @xterm/headless node-pty`, then `node look.mjs`.

| Way | Window left alone | Window resized |
|---|---|---|
| `above`: finished rows are printed, the box is erased and drawn again under them | All 30 rows, nothing stray | All 30 rows, and 4 stray pieces of old boxes, in both terminals |
| `careful`: the same, but it works out how the old box has wrapped before erasing | All 30, nothing stray | Nothing stray. All 30 in tmux; 2 finished rows were erased in xterm.js |
| `whole`: the app has the whole window and prints the rows when it ends | All 30, nothing stray | All 30, nothing stray, in both |

The two ways also sent about 110,000 and 9,000 bytes. That is not a fair race: `whole` sends only lines that
changed, and `above` draws its box again each time.

What it does not show: other terminals, Windows, a slow line, or how it looks while the window is moving. One run each.
