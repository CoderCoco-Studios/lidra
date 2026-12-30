---
title: JavaScript libraries in pages and .wasm files
summary: How an imported JavaScript library runs in a native program, a web page and a .wasm file, how to call the browser from Lidra, and JavaScript compiled to WebAssembly with no engine.
---

You import a JavaScript library the same way everywhere, and Lidra picks what runs it. A native program runs the library in Node. A web page has no Node, but it has a JavaScript engine: the browser's. A `.wasm` file for the command line has neither, so there the library itself is compiled to WebAssembly, and no engine goes inside.

The import, the types, the calls and `JSError` stay the same in all three. This page covers the two WebAssembly outputs. Importing a library in the first place is on [JavaScript](../interop/javascript.md).

```lidra
import slugify from js "slugify" for Blog

fn address(title: Text) -> Text fails JSError { try slugify(title) }
test address("Hello, World") == "Hello-World"
```

| You build | What runs the library |
| --- | --- |
| `lidra build blog.lid` | Node, in a helper beside the program |
| `lidra build blog.lid --page` | The browser's own JavaScript engine |
| `lidra build blog.lid --wasm` | Nothing extra: the library itself becomes WebAssembly |

## Which libraries fit a browser

Lidra finds out by itself, by trying:

| Step | Finds |
| --- | --- |
| It puts the library and all it needs into one file, as for a browser, with esbuild | A library that needs a part of Node, such as `fs`, or native code. Where a package offers another file for browsers, that one is taken |
| It loads that file where only what a browser's worker has is there | A library that asks for something else as it starts |
| `lidra test --wasm` runs your tests with it | A library that asks for something missing only in some call |

The first two steps take about a second and are remembered. `lidra check` asks only where nothing else keeps the program out of a page. Its answer names the import and what it needs:

```console
$ lidra check host.lid
OK: 1 goal, 1 function, 1 action, 1 view, 0 tests
Layers: page yes. terminal yes. window yes. phone yes. native window yes.
Needs Node 22.24, for node:os
Node here cannot refuse the network, so nothing holds node:os back from it. Node 25 can
native: yes. page: no, node:os needs Node's os (host.lid:6). wasm: no, it has a Screen. phone: no, it does not list phone (host.lid:3) and 1 more.
```

`lidra build --page` then refuses at that line:

```console
$ lidra build host.lid --page
host.lid:6:1: node:os needs Node's os, which a web page does not have
  import hostname from js "node:os" for Host
  ^
  goal Host: Say what this machine is called.
```

In a trial with 36 well-known packages, 31 fitted: lodash, zod, dayjs, axios, marked and others. sharp, express, pg and commander need Node. jQuery needs to be on the page itself, which [Calling the browser from Lidra](#calling-the-browser-from-lidra) covers.

A call that still meets something missing gives back a `JSError` that says what is missing.

:::why
A list of known packages is never complete and goes out of date. Trying the library answers for every package, including the one published yesterday.
:::

## In a page

In a page built with `--page`, a library runs in the program's own worker, beside what you see.

| | In a page |
| --- | --- |
| A call | Direct, since the library and the program share one worker |
| A call that gives a promise | The program waits for it, and other tasks go on |
| A Lidra function that you give a library | Runs at once, inside the library's call. It cannot wait there, for time, the network, a file or another task. If it tries, the call fails with a `JSError` that says so |
| The page | Out of reach. A library in the worker has nothing to draw on |
| Loading | All libraries are loaded before the program starts, from `packages.js` in the page's folder |
| An error thrown | A `JSError` |
| A library that never ends its work | Stops the program, though not the page |

## Calling the browser from Lidra

Some packages, and most of what a browser can do, exist only on the page itself. An import says so with `access Browser`:

```lidra
import slugify from js "slugify" for Titles
import set_item from js "browser:localStorage" for Titles
  access Browser

action typed(words: Text) { title = words }

action make() fails JSError {
  made = try slugify(title)
  try set_item(key: "last", value: made)
}
```

`browser:` in place of a package names what the browser itself has, as `node:` does for Node. TypeScript's own declarations of the browser give the types, so `lidra check` writes the typings for you:

```lidra
typings for js "browser:localStorage"

fn get_item(key: Text) -> Option<Text>

fn set_item(key: Text, value: Text)
```

You call such a function like any other Lidra function:

1. Your program calls it.
2. It runs on the page, in the browser.
3. Your program waits for the answer, as for a promise, and other tasks go on.

A package from npm works the same way: `import confetti from js "canvas-confetti" for Orders` with `access Browser` under it.

```console
$ lidra build titles.lid --page
Built titles_page
```

When you build the page, such an import becomes a small piece of JavaScript, `browser.js`, bundled into the page's folder. Your own Lidra code is still WebAssembly, and calls it.

| | With `access Browser` |
| --- | --- |
| Where it works | Wherever a browser draws your `Screen`: a built page, and `lidra run` with the [`page` place](browser.md) |
| Without a `Screen` | Refused |
| In a terminal | The call gives a `JSError` |
| In a `.wasm` file | Not possible |
| What stays on the page | Is held, such as an element, and calls can be made on it |
| A Lidra function that you give it | Is told what happened, and gives nothing back, since the page cannot wait for the program |
| What needs a press, such as full screen | Works in the job that the press starts |
| What it can reach | The whole page, and the network. That is why the import has to say it |
| The page's content policy | Is loosened for such a page, so that the library can load what it asks for |
| Cost of a call | About 50 µs in a trial |

:::warning
A library with `access Browser` can read and change everything on the page and can reach any site. What it changes on Lidra's own elements may be changed back by the next draw. For a chart, a map or anything else that draws a part of the screen, use a [view drawn by JavaScript](../screens/javascript-views.md), which gives it a place of its own.
:::

An app that lists no place and imports a library with `access Browser` opens in the browser, never in a [window](window.md).

## JavaScript as WebAssembly, with no engine

In a `.wasm` file for the command line there is no engine to borrow. A tool called Porffor turns the library, and all it needs, into C ahead of time, and Lidra builds that into your file.

```console
$ lidra check blog.lid
OK: 1 goal, 2 functions, 1 test (1 run)
Needs Node 22.24, for slugify
Node here cannot refuse the network, so nothing holds slugify back from it. Node 25 can
native: yes. page: no, it has no Screen. wasm: yes.
$ lidra build blog.lid --wasm
Built blog.wasm
```

The file runs in any WASI host, with no Node packages beside it and no JavaScript engine inside. The host script is the one on [WebAssembly](webassembly.md#one-file-for-the-command-line):

```console
$ node --no-warnings --no-turbo-fast-api-calls host.mjs blog.wasm "Hello, World" "Lidra 0.2"
Hello-World
Lidra-0.2
```

The native program prints the same two lines, with Node running the library. Here `slugify` added about 1.3 MB to the file.

Only libraries that a reachable call needs go into the file, and they share one set of JavaScript's own functions.

### Not every call works

The compiler is young. In a trial of 135 calls into 16 well-known packages, 123 gave the right answer, 6 gave an error, and one package with 6 calls could not be built. No call gave a wrong value. So test what you use:

```console
$ lidra test blog.lid --wasm
OK: 1 goal, 2 functions, 1 test (unchanged)
Needs Node 22.24, for slugify
Node here cannot refuse the network, so nothing holds slugify back from it. Node 25 can
wasm: 1 test gave the same.
```

`lidra test --wasm` runs your tests with the compiled library, and shows a call that fails only there. `lidra check` names a library that does not fit, and advises a test where no test calls a compiled library.

| | Compiled into the file | In Node |
| --- | --- | --- |
| A loop of 20 million steps, start included | 0.33 s | 0.12 s |
| Added to your file | 0.8 to 20 MB. For marked, 4.7 MB | Nothing |
| First build | 5 to 50 s for each library, then remembered | |

Limits:

- A library that writes code while it runs, with `eval` or `new Function`, cannot work. ajv is one.
- There is no network in a `.wasm` file, and no `fetch`, `URL` or `Headers`.
- A library's dates are in UTC there.
- Node 22 can crash while it runs such a file. Start it with `node --no-turbo-fast-api-calls`, or use Node 24.
- Lidra keeps to one version of Porffor, and takes a newer one only when the trial's packages do no worse.

:::why
No engine goes into the file because an engine is a large and slow thing to carry: with a small engine packed inside, the same loop took 2.4 s. A page keeps using the browser's engine, which is already there and faster, and the page stays small.
:::

## Holding a library back

The `access` line under an import says what a library may reach. In WebAssembly it means this:

| Line | In a page | In a `.wasm` file |
| --- | --- | --- |
| None, or `access none` | `fetch` and the like are taken away | There is none |
| `access Network` | May ask any site that allows it | Not possible |
| `access Files`, `access Programs` | Not possible | Not possible |
| `access Browser` | Runs on the page, and may reach all of it and the network | Not possible |
| `access everything` | As `access Network` | As with none |

What one import says holds for all JavaScript libraries of the program, since they share one place. What the browser keeps for the page is out of their reach. As in Node, this guards against accidents and not against malice: see [Access, crashes and unsafe](../interop/access-and-safety.md).

## What the machine needs

| To do this | You need |
| --- | --- |
| Check and build a page with JavaScript libraries | Node, for fetching and bundling. esbuild is fetched once by the tool |
| Build a `.wasm` file with JavaScript libraries | Node 22 or newer. Porffor is fetched once by the tool, from its source |
| Run the built page | A browser. No Node |
| Run the built `.wasm` file | A WASI host. No Node packages |

Compiling JavaScript for a `.wasm` file has not been tried on Windows.

## See also

- [JavaScript](../interop/javascript.md): importing a library, typings and `JSError`.
- [WebAssembly](webassembly.md): `--page` and `--wasm`.
- [Views drawn by JavaScript](../screens/javascript-views.md): a chart or a map on the screen.
- [Where a library runs](../interop/where-libraries-run.md).
- [Access, crashes and unsafe](../interop/access-and-safety.md).
