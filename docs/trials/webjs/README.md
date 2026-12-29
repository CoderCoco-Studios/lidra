# Trials: JavaScript libraries in WebAssembly programs

Used by the [webjs](../../intent/webjs/webjs-design.md) design. One Linux machine, esbuild 0.28.2, Node 22, Clang 18,
2026-12-26. Written to learn, not to keep.

| File | Shows |
|---|---|
| `fits.mjs` | Puts each package together for a browser with esbuild, then loads it where only what a browser's worker has is there |
| `engine.c` | Runs JavaScript in QuickJS-ng 0.18, built with Clang for `wasm32-wasi` |
| `ahead.mjs` | Compiles packages to WebAssembly with Porffor 0.0.0-alpha.29 and no engine, and compares many calls of each with Node |
| `page.mjs` | Calls libraries and the browser's own functions, which run on the page, from a worker that waits |

**Which packages fit a browser**: 20 of 24.

| | Packages |
|---|---|
| Fit, and loaded | slugify, lodash, marked, nanoid, dayjs, uuid, zod, chalk, axios, chart.js, d3, papaparse, date-fns, @noble/hashes, fflate, ajv, decimal.js, validator, cheerio, js-yaml |
| Need what only Node has | sharp (`child_process`, `fs`), better-sqlite3 (`fs`, `path`), jsonwebtoken (`buffer`, `crypto`), express (`node:zlib` and more) |

Each took 3 to 45 ms. Most became 1 to 130 KB, the largest 447 KB (zod). That chart.js and d3 load does not mean that they can draw: that part
asks for the page, which a worker does not have.

**An engine inside the file**: 1.3 MB, 0.47 MB compressed. slugify, marked, decimal.js, zod, date-fns and lodash each gave the right answer to one
call. A program took about 0.16 s from start to end, Node's own start included. A loop of 20 million steps took 2.4 s, and 0.13 s in Node. A QuickJS of 2021 is
smaller (0.8 MB), and could not run marked and zod.

**Compiled ahead of time, with no engine**: 123 of 135 calls gave what Node gives. No call gave a wrong value: the others gave an error.

| Package | Right | Size, compressed | | Package | Right | Size, compressed |
|---|---|---|---|---|---|---|
| slugify | 8 of 8 | 2.5 MB, 0.7 | | yaml | 8 of 8 | 7.9 MB, 1.0 |
| dayjs | 5 of 9 | 2.7 MB, 0.7 | | zod | 10 of 10 | 7.9 MB, 1.7 |
| decimal.js | 9 of 9 | 1.6 MB, 0.4 | | d3 | 8 of 9 | 3.9 MB, 1.0 |
| lodash | 13 of 14 | 4.6 MB, 1.2 | | highlight.js | 6 of 6 | 8.4 MB, 2.1 |
| marked | 9 of 9 | 7.3 MB, 0.7 | | katex | 5 of 5 | 4.4 MB, 1.1 |
| date-fns | 9 of 9 | 1.9 MB, 0.5 | | mathjs | 8 of 8 | 19.9 MB, 4.0 |
| papaparse | 7 of 7 | 3.1 MB, 0.8 | | uuid | 6 of 6 | 0.8 MB, 0.2 |
| validator | 12 of 12 | 4.7 MB, 1.1 | | crypto-js | Not built | |

- **dayjs** fails where it changes a date: `date[name](5)`, with the name of the function in a variable, gives an error for a `Date`. lodash and d3 fail in one
  call each that writes code as it runs. ajv does only that, so it cannot be used.
- **crypto-js** brings Porffor's own copy of Node along, sockets included, which do not build for WebAssembly. Others did too, until `crypto` was replaced by a few lines.
  As a program for Linux all 6 of its calls were right.
- **Memory**: a program that made 20,000 objects 200 times ran in 64 MB, since the memory was collected between the calls. Without that it was full at once.
- **Speed**: the loop of 20 million steps took 0.33 s, start included, and 0.12 s in Node.
- **On other systems**: Porffor has ready-made programs for Linux and macOS. Its compiler is JavaScript and ran in Node 24 too, on Linux. Windows was not tried.
- **Node 22** itself crashed now and then as it ran these files. Node 24 ran one 60 times without that.

**On the page**, in Chromium: from a worker, `canvas-confetti` drew, jQuery read a heading through a held result, and the browser's clipboard, storage and full
screen worked after a press. A call took 46 µs. Something missing gave its error. Firefox and Safari were not tried.
