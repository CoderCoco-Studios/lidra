---
title: WebAssembly
summary: Building a program as one .wasm file for the command line or as a page for any web host, what it can use there, and how the checker says what fits.
---

A native program has to be built for each system and handed over as a file. As WebAssembly, the same Lidra program becomes one file that runs on every system, or a web page that opens from a link. Nothing changes in the language: the same steps become WebAssembly in place of machine code.

There are two outputs. `--wasm` is for a command-line program. `--page` is for an app with a `system.Screen`.

| | `--page` | `--wasm` |
| --- | --- | --- |
| For | A program whose `main` asks for a `system.Screen` | A command-line program |
| Writes | A folder of plain files, `calculator_page` | One file, `word_count.wasm` |
| Runs in | A browser, on phones too | Wasmtime, Node and other hosts of WASI 0.1 |
| Needs | Any web host. No server of its own | The host |
| Several tasks | Take turns. What waits, waits at the same time | Run one after another |

## One file for the command line

```console
$ lidra build word_count.lid --wasm
Built word_count.wasm
```

The file holds the program and Lidra's runtime. A WASI host runs it, and decides which folders the program may see. With Node, a short script is the host:

```js
import { WASI } from 'node:wasi';
import fs from 'node:fs';
const [, , file, ...words] = process.argv;
const wasi = new WASI({ version: 'preview1', args: [file, ...words], preopens: { '.': '.' }, returnOnExit: true });
const { instance } = await WebAssembly.instantiate(fs.readFileSync(file), wasi.getImportObject());
process.exitCode = wasi.start(instance);
```

```console
$ node --no-warnings host.mjs word_count.wasm story.txt
3 the
2 and
1 cat
1 dog
1 bird
```

The native program prints the same lines for the same file, and ends with the same exit code. That is the promise of this output: one program, the same results everywhere.

`system.Files` reaches only the folders that the host was told to give, here the current folder through `preopens`. Words after the file's name arrive in `settings.words`, as in a native program.

## A page for any web host

```console
$ lidra build counter.lid --page
Built counter_page
```

```text
counter_page/
  index.html      the page, with its content policy
  host.js         starts the program, or says that the browser is too old
  worker.js       runs the program
  program.wasm    your program
  page.js         draws, and hears the person
  page.css
  frame.html  files.js  turns.js  zones.js
```

Copy the folder to any web host. It needs no server of its own, no build step and no special headers. Opened as a file from disk it says so, because browsers do not start a worker from a file:

```text
Loading. If nothing comes, this page was opened as a file. It needs a web server: lidra run with --on web is one.
```

To see the built page on your machine, let the tool serve it:

```console
$ lidra run counter.lid --on web
Showing Counter at http://127.0.0.1:27952/
```

`--on web` builds the page, serves it from memory and opens the browser. It uses the same port for the same program each time, if that port is free, so the page finds the files that the browser kept for it. It leaves no folder behind, and runs until you stop it with Ctrl-C.

### How the page works

The whole program runs inside the browser. There is no native program behind it.

```text
  The page: draws, and hears the person  <--messages-->  A worker: your program
                                                            |          |
                                          Files kept by the browser   The network, through the browser
```

- **The program runs in a worker of its own**, so the page stays quick while the program works out something long.
- **The page's code is the same** that a native program serves for the [`page` place](browser.md). Its messages go to the worker in place of a socket.
- **A task is a call that the browser suspends** while it waits. Tasks go on one at a time, so work that never waits gains nothing from several tasks.
- **A bug** shows its words on the page, as from a native program.
- **The folder has a content policy.** The page loads only its own files, and asks only the sites that the program's `system.Network` allows.

Browsers it needs: Chrome or Edge 137, Firefox 153, Safari 27, or any later one. An older browser shows a page that says so.

:::why
Tasks are calls that the browser suspends, not threads with shared memory, because threads need response headers that many web hosts cannot send. The program runs in a worker and not in the page itself, because long work would freeze the page.
:::

## What a program can use

| | `--page` | `--wasm` |
| --- | --- | --- |
| Values, dates, errors, rules, limits | The same | The same |
| `system.Clock`, `system.Random`, `system.Settings` | Yes | Yes |
| `system.Terminal` | Prints to the browser's console | Yes, without terminal views |
| `system.Screen` | Yes, all of it | No |
| `system.Files` | A private folder that the browser keeps for this page | The folders that the host was told to give |
| `system.Network` | Yes, to sites that let web pages ask them | No |
| `Queue`, and jobs beside a screen | Yes | No |
| `system.Programs`, serving requests, serving agents | No | No |
| C, Rust and Go libraries | Sealed inside | Sealed inside |
| JavaScript libraries | Those that fit a browser | Those that can be compiled |
| Python and Java libraries | No | No |

JavaScript libraries have [a page of their own](javascript-in-wasm.md).

## Lidra tells you what fits

You do not have to remember the table. `lidra check` ends with a line that says where the program can run, and names the first thing in the way:

```console
$ lidra check greet.lid
OK: 1 module, 2 functions, 1 test (1 run)
native: yes. page: no, it has no Screen. wasm: yes.
```

```console
$ lidra check status.lid
OK: 1 module, 1 function, 0 tests
native: yes. page: no, it has no Screen. wasm: no, it reaches the network.
```

The checker finds this by following what `main` can reach. `lidra check` only reports it. `lidra build` refuses, and names the line and what to do:

```console
$ lidra build status.lid --wasm
status.lid:3:36: a .wasm file for the command line cannot reach the network yet
  fn main(terminal: system.Terminal, net: system.Network) {
                                     ^
  module Status: Say whether a site answers.
```

```console
$ lidra build greet.lid --page
greet.lid:6:4: a web page shows a Screen, and this program has none
  fn main(terminal: system.Terminal, settings: system.Settings) {
     ^
  try: lidra build greet.lid --wasm
  module Greet: Greet whoever is named.
```

| The line says | Meaning |
| --- | --- |
| `it has a Screen`, `it has no Screen` | `--wasm` is for command-line programs, `--page` for apps |
| `it reaches the network` | `main` asks for a `system.Network`, which a `.wasm` file does not have |
| `it starts other programs`, `it serves agents`, `it answers requests` | Neither output can do these |
| `it has a Queue` | In a `.wasm` file tasks run one after another, so a queue would never be read |
| `it does not list page` | The app's `on` line names places, and `page` is not among them |
| `... cannot be sealed`, `... needs Node's fs` | A library is in the way. The import's line follows in parentheses |

### Making it a promise

A program that must stay able to run as a page, or as a `.wasm` file, says so in [the project file](../packages/project-file.md). Then `lidra check` refuses too, long before anyone tries to build:

```lidra
project Status
  builds wasm
```

```console
$ lidra check status.lid
status.lid:3:36: a .wasm file for the command line cannot reach the network yet
  fn main(terminal: system.Terminal, net: system.Network) {
                                     ^
  module Status: Say whether a site answers.
```

## Testing as WebAssembly

`lidra test --wasm` runs the tests natively, as always, then builds the same tests as WebAssembly, runs them in Node, and reports each one that differs:

```console
$ lidra test word_count.lid --wasm
OK: 1 module, 5 functions, 5 tests (unchanged)
Not proved yet:
  choice whole_files: Reads each file at once. Line by line lost: books fit in memory easily.
wasm: 3 tests gave the same. 2 tests started tasks, which needs a newer Node: 24 or later.
```

- Tests with a mock screen need no browser.
- Tests with tasks, or that wait for a library, need Node 24 or newer, which can suspend a call. With an older Node they are left out, with a line that says so.
- A test that uses a Python or Java library is left out and counted. A test that mocks the library runs.
- JavaScript libraries run as they will in the page or the file.

## Libraries of other languages

A C, Rust or Go library is sealed inside a WebAssembly program as it is in a native one: with memory of its own, so that a crash in it gives back an error and the program goes on.

- **They run slower than in a native program.** WebAssembly cannot notice a wrong address from outside, so each access is checked. One loop took 2.8 times as long in a trial.
- **`unsafe` puts a C library straight into the program.** Rust and Go libraries stay sealed all the same.
- **Libraries that run `together` in a native program take turns here.**
- **A library that calls itself without end** is stopped after 2,500 calls and gives an error.
- **A library that needs the network, other programs or a helper cannot be sealed.** `lidra check` names its line, as for `zlib` taken from the system: `wasm: no, zlib cannot be sealed (shell.lid:3)`.
- **The first build with a Go library takes a minute or more.** The result is kept for later builds.

[Where a library runs](../interop/where-libraries-run.md) has the whole picture.

## What the machine needs

| To do this | You need |
| --- | --- |
| Build `--wasm` or `--page` from a program that is only Lidra, or uses JavaScript libraries | The `lidra` tool. It holds the linker and the C library of WASI |
| Build one that imports a C, Rust or Go library | Clang, `wasm-ld` and wasi-libc as well. On Debian and Ubuntu: `sudo apt install lld wasi-libc libclang-rt-dev-wasm32`. Elsewhere, install the WASI SDK and set `WASI_SDK_PATH` to its folder |
| Run `lidra test --wasm` | Node 22 or newer. Node 24 for tests with tasks |
| Run a `.wasm` file | A WASI host |
| Open a page | A browser from the list above |

When something is missing, the tool says what and how to get it:

```text
what builds WebAssembly is not all here: 'bits/wordsize.h' file not found
  try: sudo apt install lld wasi-libc libclang-rt-dev-wasm32, or set WASI_SDK_PATH to the folder of a WASI SDK
```

## Good to know

- **Loading a page again starts the program anew**, since the program lives in the page. A native program behind a page goes on. Save what should last.
- **A redirect can be an error.** The browser follows redirects by itself. Where `system.Network` is limited to some sites, a redirect therefore gives an error, because it could lead to another site.
- **`system.Network` in a page is the browser's.** A site answers only if it lets web pages ask it.
- **The private folder belongs to the page's address.** Another address, or another browser, has another folder.

:::planned
Not in Lidra 0.2.0: the network and several tasks at once for `--wasm`, a page that works with no connection, and a page that can be installed.
:::

## See also

- [JavaScript libraries in pages and .wasm files](javascript-in-wasm.md).
- [The browser](browser.md): the `page` place with a native program behind it.
- [Where a library runs](../interop/where-libraries-run.md).
- [lidra build](../tool/build.md) and [lidra test](../tool/test.md).
- [The project file](../packages/project-file.md): the `builds` line.
- [How code becomes a program](compilation.md).
