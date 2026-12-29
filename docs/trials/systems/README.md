# Trials: Lidra programs built for macOS and Windows

Used by the [systems](../../intent/systems/systems-design.md) design. One Linux machine, 2026-12-26, with the Clang, headers and libraries of
Zig 0.17.1 (`pip install ziglang`), which can build for other systems. The C is what Lidra writes, kept with `LIDRA_KEEP_C`.

```
LIDRA_KEEP_C=todo.c lidra build todo.lid
python -m ziglang cc -target aarch64-macos -std=c11 -O1 -w -o todo todo.c
python -m ziglang cc -target x86_64-windows-gnu -std=c11 -O1 -w -o todo.exe todo.c
```

| Of the 17 programs in `examples` | As it is | With a header put before it |
|---|---|---|
| `aarch64-macos` | 10 build | All 17, with `memrchr.h` |
| `x86_64-windows-gnu` | 3 build: `hello`, `invoices`, `stations` | 8, with `for_windows.h`: also `calculator`, `todo`, `sums`, `numbered`, `reading_list` |

`links` and `word_count` still miss a few functions, and the seven programs with a screen sockets, `poll` and signals.

What it does not show: that any of them runs. Wine 9 crashed on this machine before it started a program, and there is no Mac here.
