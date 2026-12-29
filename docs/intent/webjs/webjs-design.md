---
prefix: WEBJS
---
# JavaScript libraries in WebAssembly programs

Status: approved and built.

## Context and Design Philosophy

A native program runs its JavaScript libraries in Node. A web page has no Node, but it has a JavaScript engine: the browser's. A `.wasm` file for the command line has neither, so there the library
itself is compiled to WebAssembly, and no engine goes inside.

The import stays the same, and so do the types, the calls and `JSError`. Figures come from
[trials](../../trials/webjs/README.md).

```
import slugify from js "slugify" for Blog

lidra build blog.lid            Node runs slugify
lidra build blog.lid --page     the browser runs it
lidra build blog.lid --wasm     slugify is compiled into blog.wasm
```

## Which libraries fit

`lidra check` finds out by itself, in three steps. For a page the first two take about a second, for a file 5 to 30 s, and
both are remembered. It asks only where nothing else keeps the program out.

| Step | Finds |
|---|---|
| Puts the library and all it needs into one file, as for a browser | A library that needs a part of Node, such as `fs`, or native code. Where a package offers another file for browsers, that one is taken |
| Loads that file where only what a browser's worker has is there | One that asks for something else as it starts |
| `lidra test --wasm` runs the program's tests with it | One that asks for it only in some call |

Of 36 well-known packages 31 fitted. The answer names the import, and what it needs:

```
native: yes. page: no, resize needs Node's child_process and fs (photos.lid:4). wasm: no, it has a Screen.
```

A call that still meets something missing gives back a `JSError` which says what: `chart.js needs the page's document, and libraries run beside the page`.

## In a page

- **The browser's engine runs it**, in the program's own worker, so a call is direct.
- **A call that gives a promise waits**, and other tasks go on.
- **A function given to a library** runs at once, inside the library's call. The browser cannot suspend a library, so a function that would wait there, for time, the network, a file that the page keeps or other tasks, fails with a `JSError` that says so.
- **Nothing to draw on.** Libraries cannot change the page from there.
- **All are loaded before the program starts**, from `packages.js` beside it.
- **An error thrown** gives a `JSError`. A library that never ends its work stops the program, though not the page.

## On the page

Some packages, and most of what a browser can do, are only there on the page itself. An import says so:

```
import confetti from js "canvas-confetti" for Orders
  access Browser

import share from js "browser:navigator" for Orders
  access Browser
```

- **`browser:` names what the browser itself has**, as `node:` does for Node. TypeScript's own declarations of the browser give the types.
- **It runs on the page**, from a script that the build bundles. The program waits as for a promise. A call takes about 50 µs.
- **What stays there is held**, such as an element, and calls can be made on it.
- **A function given to it** is told what happened and gives nothing back, since the page cannot wait for the program.
- **What needs a press**, such as full screen, works in the job it starts.
- **It can reach the whole page, the network included**, so the import has to say it.
- **It works wherever a browser draws the `Screen`**, so with `lidra run` too. Without a `Screen` it is refused, and in a terminal the call gives a `JSError`.

**What draws a part of the screen**, such as a chart or a map, is an `import view`, which gives it a place of its own. What a library with
`access Browser` changes on Lidra's own elements may be changed back.

## In a file for the command line

- **Compiled ahead of time**: Porffor turns the library and all it needs into C, and Lidra builds that with the rest. No engine goes in.
- **Only libraries that a reachable call needs** go in, and share one set of JavaScript's own functions.
- **Memory is given back between calls**, when none of the library's code is running. In the middle of a call, WebAssembly hides some values from the collector.
- **What does not work**: a library that writes code as it runs (`eval`, `new Function`), as ajv does, and `fetch`, `URL` and `Headers`. Dates are in UTC.
- **Node 22** can crash as it runs such a file, unless it gets `--no-turbo-fast-api-calls`.

`lidra check` compiles and starts each library, and names one that does not fit. The compiler is young, so some
calls fail. `lidra test --wasm` runs the tests with the compiled library, and `lidra check` advises a test where a library has none.

| | Compiled | In Node |
|---|---|---|
| 135 calls of 16 well-known packages | 123 right. 6 gave an error, and one package with 6 calls was not built | All |
| A loop of 20 million steps, start included | 0.33 s | 0.12 s |
| Added to the file | 0.8 to 20 MB. he 1.3 MB, marked 4.7 MB | |
| First build | 5 to 50 s, then remembered | |

No call gave a wrong value. dayjs, for example, gave an error where it had to add a month.

## Holding it back

| Line | In a page | In a file |
|---|---|---|
| None, or `access none` | `fetch` and the like are taken away | There is none |
| `access Network` | May ask any site that allows it | Not possible |
| `access Files`, `access Programs` | Not possible | Not possible |
| `access Browser` | Runs on the page, and may reach all of it and the network | Not possible |
| `access everything` | As `access Network` | As with none |

What one import says holds for all JavaScript libraries of the program, as in Node, since they share one place. What the
browser keeps for the page is out of their reach, as is the line between the program and its page. As in Node, this guards against accidents and not against malice.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Who runs it in a page | The browser's engine | An engine inside, as in a file | The browser's is there already and about 19 times faster |
| Where in the page | The program's worker | A worker of its own | A library must get the value of a program's function at once. Between workers that needs headers that many web hosts cannot send |
| Reaching the page | `access Browser` in the import | Lidra finds out by itself | A library there can change and read everything. That must be asked for, as with files |
| | | Every library on the page | A long call would stop the page, and each call would cost 50 µs |
| The browser's own functions | `browser:` in place of a package | A Lidra function for each | There are thousands |
| A file for the command line | Compiled ahead of time, with Porffor | An engine inside: QuickJS-ng, or StarlingMonkey as componentize-js uses | The owner wants no engine. QuickJS adds only 1.3 MB, but the same loop took 2.4 s |
| | | Static Hermes | Not tried |
| Which Porffor | One fixed version, its source fetched with Git and put together by esbuild | Its ready-made program | There is none for Windows. The source runs on Node 22 |
| Compiling libraries for a page too | No | Yes | The browser's engine is there already, and a library would be megabytes in place of a few KB |
| Putting files together | esbuild, fetched once like TypeScript | A tool of our own | It knows the many rules by which packages find files |
| Finding what fits | Trying it | A list of known packages | A list is never complete, and goes out of date |

## Open Questions & Future Decisions

### Deferred
1. Compiling libraries into native programs too, so that small ones need no Node.
2. Python in the browser, through Pyodide.

### To settle while building
1. Porffor calls itself an alpha. A newer version is taken only when the trial's packages are no worse.
2. Its values have 256 MB of room in WebAssembly. More has not been tried.
3. Its compiler has not been tried on Windows.
