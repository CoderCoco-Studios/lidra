# Design tree

One folder per component design, below the [high-level design](../high-level-design.md).

| Component | Prefix | Owns |
|---|---|---|
| [language](language/language-design.md) | LANG | What every Lidra file shares: files, names, intent, functions, tests |
| [expressions](expressions/expressions-design.md) | EXPR | Values written in code, operators and their order, calls, functions as values, lines |
| [flow](flow/flow-design.md) | FLOW | Choosing, patterns, repeating, leaving early, cleaning up |
| [data](data/data-design.md) | DATA | Records, cases, changing data, types that work for many types |
| [reuse](reuse/reuse-design.md) | REUSE | Types built from parts, and functions that work on a part (built) |
| [pointers](pointers/pointers-design.md) | PTR | Lending a place to a function, and things that point at each other |
| [together](together/together-design.md) | TOG | Tasks, what happens when one fails, queues, time limits |
| [structure](structure/structure-design.md) | STR | Files, imports, the one app, kinds of test |
| [access](access/access-design.md) | ACCESS | What a program may touch, where it comes from, and how a program ends (waits for approval) |
| [testing](testing/testing-design.md) | TEST | Long tests in steps, running the whole program, and mock services, libraries and functions |
| [coverage](coverage/coverage-design.md) | COVER | Whether tests reach the code that keeps a rule, lines and branches run, and breaking code on purpose |
| [testlib](testlib/testlib-design.md) | TESTLIB | The rest of a testing library: ready-made data, saved results, speed, skipping, running some tests |
| [race](race/race-design.md) | RACE | Trying many orders of tasks in a test, and watching other languages' libraries for data races |
| [memory](memory/memory-design.md) | MEM | How memory is freed, and why nothing is copied or left behind |
| [types](types/types-design.md) | TYPE | The kinds of value, and how each crosses into other languages |
| [errors](errors/errors-design.md) | ERR | How failures are given back, handled and reported |
| [imports](imports/imports-design.md) | IMP | What an import from another language says, how the tool writes it, and what crosses |
| [js](js/js-design.md) | JS | JavaScript libraries: reading their types, one Node, what they may touch |
| [clang](clang/clang-design.md) | CLIB | C libraries: what a header leaves open, and how the author answers |
| [rust](rust/rust-design.md) | RUST | Rust libraries: reading a crate, one bridge for each, values that borrow |
| [go](go/go-design.md) | GO | Go libraries: reading a package, one runtime for all, `nil` |
| [python](python/python-design.md) | PY | Python libraries: hints, one Python, what it may touch, arrays |
| [java](java/java-design.md) | JAVA | Java libraries: class files, one JVM, `null` |
| [glue](glue/glue-design.md) | GLUE | Functions given to Go and Rust, and Rust's `async` |
| [wasm](wasm/wasm-design.md) | WASM | Programs as WebAssembly: in a web page, and for the command line |
| [webjs](webjs/webjs-design.md) | WEBJS | JavaScript libraries in those: which fit a browser, what runs them, calls into the page, and libraries compiled into a file |
| [called](called/called-design.md) | CALLED | Lidra libraries called from other languages: the packages that `lidra export` writes |
| [carried](carried/carried-design.md) | CARRIED | Libraries in other languages that such a package brings along |
| [llvm](llvm/llvm-design.md) | LLVM | Machine code without Clang: LLVM inside the tool, a runtime built once, debugging, and the code structure that this needs (approved, not built) |
| [editors](editors/editors-design.md) | EDITOR | Debugging a Lidra program from VS Code, JetBrains IDEs, Zed and Neovim |
| [packages](packages/packages-design.md) | PKG | The one file, lock and command for packages of every language |
| [publishing](publishing/publishing-design.md) | PUB | Packages written in Lidra: sharing one, using one, version numbers, what it may do |
| [systems](systems/systems-design.md) | SYS | Linux, macOS and Windows: what differs, getting Lidra, signing, how each is tested |
| [linux](linux/linux-design.md) | LINUX | Every Linux: ARM64, Alpine and old distributions, static programs, and which C library a program gets |
| [libraries](libraries/libraries-design.md) | LIB | Where other languages' libraries run, and what happens when one crashes |
| [apps](apps/apps-design.md) | APP | Programs that remember: state, actions, rules and choices, and the terminal |
| [screens](screens/screens-design.md) | VIEW | Views, what a view remembers, what a press does, slow work, and tests with nothing drawn |
| [looks](looks/looks-design.md) | LOOK | How an element is painted and how much room it takes: traits, variants, layout, readable words, fonts and pictures |
| [motion](motion/motion-design.md) | MOVE | How a change travels: entering, leaving, reordering, dragging, less motion |
| [drawing](drawing/drawing-design.md) | DRAW | Shapes as data, parts with labels, frames for a game |
| [surface](surface/surface-design.md) | SURF | Not part of Lidra: scenes for the graphics card, kept for a project of its own |
| [longer](longer/longer-design.md) | LONG | Motion that follows a scroll or a drag, or passes through several looks |
| [brought](brought/brought-design.md) | BRING | Views that a package brings: JavaScript that draws, and devices such as a camera |
| [media](media/media-design.md) | MEDIA | Video and sound from the platform's player, captions, the camera and microphone |
| [places](places/places-design.md) | PLACE | Places that rows and stacks cannot say: a corner, the edge of the window, beside something else, a menu's open list |
| [layers](layers/layers-design.md) | LAYER | What crosses between a program and what draws it, what a layer may lack, and which layer comes when |
| [values](values/values-design.md) | VAL | The standard library's functions on text, numbers, collections and bytes, and which names need nothing |
| [time](time/time-design.md) | TIME | Dates, moments, lengths of time, zones and the clock |
| [json](json/json-design.md) | JSON | How a value is written as JSON and read back |
| [outside](outside/outside-design.md) | OUT | What each access can do: network, files, settings, chance, other programs |
| [agents](agents/agents-design.md) | AGENT | MCP: the `lidra` tool for an agent, and a program's own tools |
| [page](page/page-design.md) | PAGE | The first layer that draws: a page in a browser, fed by the native program |
| [terminal](terminal/terminal-design.md) | TERM | The layer that draws the same views in a terminal: room, keys, what each element becomes, safety |
| [window](window/window-design.md) | WINDOW | An app in a window of its own, drawn by the system's web view |
| [phones](phones/phones-design.md) | PHONE | Apps on Android and iPhone: building, name and permissions, and being stopped by the phone |
| [pickers](pickers/pickers-design.md) | PICK | Tabs, one choice from a list, a day, and fields for a number, an address or a password |
| [native](native/native-design.md) | NATIVE | The layer that draws with the system's own controls |
| [tool](tool/tool-design.md) | TOOL | The `lidra` command: checking, building, running, messages |
| [kit](kit/kit-design.md) | KIT | What an agent new to Lidra reads: the guide, reference and examples, and the trial that measures them |

[constructs.md](constructs.md) lists every construct of other languages with Lidra's
answer, and [web-apps.md](web-apps.md) everything a web app can do. [Programs](../programs/README.md) written in the full language show the
designs at work.
