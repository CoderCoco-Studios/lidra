# Trials: Lidra programs as WebAssembly

Used by the [wasm](../../intent/wasm/wasm-design.md) design. One Linux machine, Clang 18, wasi-libc of 2023, WABT 1.0.34, Node 22,
Chrome 159, 2026-12-26. The C that Lidra writes was changed by hand and built for `wasm32-wasi`, to learn, not to keep.

| File | Shows |
|---|---|
| `setjmp.c` | What Clang calls for `setjmp` and `longjmp`, which wasi-libc of that age does not have |
| `tasks.h` | Threads as tasks that take turns. Each is a call that the browser suspends (JSPI), with its own stack and its own thread's values |
| `worker.js`, `host.js` | The program in a worker of the page, and Lidra's `page.js` unchanged, with messages in place of its web socket |
| `node.mjs` | Runs a program for the command line |
| `sealed.c` | A library sealed inside a program that is itself WebAssembly, and a crash in it |
| `turns.lid` | Three tasks that wait, and a time limit |

| Tried | Result |
|---|---|
| `hello` and `calculator` in Node | The same output as the native programs. 166 KB and 209 KB, not made small |
| `calculator_screen` in Chrome, with no native program | Works. 280 KB with `-Oz`, 93 KB as sent, and 24 KB for `page.js`. Ready 60 ms after the page asked for it |
| Three tasks of 0.3 s in a block, in Chrome | 0.305 s in all. Native: 0.300 s |
| `clock.within(limit: 100.milliseconds, ...)` in Chrome | Stopped after 102 ms |
| Counting the primes up to 3 million | 1.42 s in Node, 0.81 s native |
| A sealed library inside | The crash was kept out. 0.83 s, against 0.29 s in a native program with the same checks |

Browsers can suspend a call since Chrome 137, Firefox 153 and Safari 27, the last from September 2026
([status](https://web-platform-dx.github.io/web-features-explorer/features/wasm-jspi)). Node 22 cannot without a flag.
WASI 0.3 was released in June 2026 ([article](https://bytecodealliance.org/articles/WASI-0.3)). It brings waiting for several
things at once, and its support for C was still in progress.
