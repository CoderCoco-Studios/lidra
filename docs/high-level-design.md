# High-Level Design: Lidra

Status: approved by the owner, except for the names in `system`, which wait for approval.

Lidra is a small typed language, written and read mainly by AI agents, in which
the reason for the code is part of the code. It compiles to native programs,
calls libraries from other languages as they are, and can be called from them.
It also compiles to WebAssembly, for the command line or as a web page, when nothing
it imports needs a helper.

## Problem

An agent changing a codebase can read what the code does. It cannot read what
the code is for, what must never break, or which odd-looking parts are
deliberate. Those answers sit in documents that drift, or in someone's head,
so the agent guesses, and "fixes" things that were done on purpose.

## Approach

1. **Intent is code.** A file's first line says what it is for, a `goal` what one
   function or type is for, a `rule` what must always hold, a `choice` what was
   decided and what lost. The checker enforces the links.
2. **Functions, plus one way to remember.** Most code is plain functions. A
   program that must remember something is an `app`: its `state`, and the only
   `action`s that can change it. There are no classes.
3. **Access is handed over.** Lidra code can reach the terminal, files or network
   only through a parameter it was given, such as `files: system.Files`.
4. **Proof sits beside the code.** `test` lines follow what they test, and name
   the rule or choice they prove.
5. **Errors are given back, not thrown.** A function lists every error it can
   give back after `fails`, and a caller cannot ignore one.
6. **One familiar look.** Braces, infix operators and short names, with one
   formatter.
7. **Any library, one language.** Published C, JavaScript, Python, Rust, Go and Java
   libraries are used unmodified, with Lidra syntax. Programs in
   those languages can call Lidra libraries too.

```
app Calculator "Quick sums in the terminal, with a running total."
  rule safe_divide "Dividing by zero shows a message and keeps the total."
  choice in_order "2, then + 3, then * 4 gives 20. Math-class order (14) lost: people expect a running total."
  state total: Decimal = 0

error CannotDivide(total: Decimal) "Can't divide by 0. Still {total}."

action set(n: Decimal) { total = n }
action add(n: Decimal) { total = total + n }
action multiply(n: Decimal) { total = total * n }
action divide(n: Decimal) fails CannotDivide
  keeps safe_divide
{
  if n == 0 { fail CannotDivide(total) }
  total = total / n
}

test in_order: after [set(2), add(3), multiply(4)] total == 20
test safe_divide: typing ["8", "/ 0"] shows ["8", "Can't divide by 0. Still 8."]
```

**What an action is.** An action reads like ordinary assignment, but it is a
function from the old state to a new one. If it fails, the old state stays.
Nothing else can change state, so the list of actions is the complete list of
ways the program can change, and any run can be replayed from its actions.

## Target users

- **AI agents (primary).** They write Lidra as text files and run the checker.
- **The owner.** Reviews goals, rules, choices and pictures drawn from them.

## Goals

Thresholds are proposals until first measured.

| # | Goal | Measure |
|---|---|---|
| G1 | Intent prevents wrong changes | On tasks that tempt an agent to break a rule, it breaks at most half as many with intent present as with it removed |
| G2 | Existing models can write it | With a one-page guide, examples and the checker, an agent passes 8 of 10 small tasks |
| G3 | Intent stays honest | Every exported function and app reaches a goal; every rule and choice has a passing test or is reported as untested |
| G4 | Intent cannot be quietly removed | Every changed or deleted goal, rule, choice or proving test is listed for the owner's approval |
| G5 | Runs widely | The same program gives the same results on Linux, macOS and Windows and as WebAssembly, unless what it uses rules WebAssembly out |
| G6 | Any library | One program calls a published C, JavaScript, Python, Rust, Go and Java library, none of them modified, and its author writes only Lidra |
| G7 | Any caller | One Lidra library is called from C, JavaScript, Python, Java, Rust and Go with no glue written by hand |
| G8 | Small | Guide ≤ 2,000 tokens; this document ≤ 2,400 words; each component design ≤ 1,500 |

## Non-goals

- Training a model.
- Classes, inheritance, null, exceptions, macros, conversions that could lose
  something without being asked for, global mutable state.
- A drawing engine of Lidra's own. A `view` says what a screen shows; a layer
  that can be swapped draws it.
- Proving that a sentence of intent is true. The owner judges that.

## Tenets

Higher wins.

1. **Intent over brevity.** Pay tokens for why, not for ceremony.
2. **Familiar over novel**, unless the new form carries intent.
3. **Checkable over expressive.**
4. **One way over many.**
5. **Borrow over build.**

## System design

```mermaid
flowchart LR
  A["Agent"] -->|writes| S["Lidra files in Git"]
  S --> R["Reader and formatter"]
  R --> C["Checker: types, access, intent links"]
  C -->|errors that name the rule| A
  C --> B["C code"]
  B --> N["Native program"]
  B --> W["WebAssembly file or web page"]
  N --> T["Test runner"]
  T -->|failed proofs| A
  N <-->|messages| L["Helpers: libraries that run beside it"]
  C --> I["Intent map"]
  I -->|picture and changed rules| O["Owner"]
  K["Agent kit: guide, examples, instructions"] --> A
```

One command-line tool, `lidra`, holds it all: `check`, `run`, `why <name>` (the
path from code up to its goal), `intent` (the goal tree without code), and
`build` (what `project.lid` lists: native, a web page, WebAssembly or an Android app).

**One compiler.** Lidra compiles straight to LLVM, which turns a program into native
machine code or a WebAssembly file. Clang only compiles C libraries and the C that Lidra's
own runtime is written in.

**Links stay fresh.** Each link records the wording of the intent it was
reviewed against. When a goal, rule or choice changes, everything under it is
reported for another look.

**Calling other languages.** An import names the language and the library's
usual package name. From there it is used like Lidra code:

```
import slugify from js "slugify"
  access none
  rule plain_address "A page address has only small letters, digits and dashes."

test plain_address: slugify("Hello World!", lower: true, strict: true) == "hello-world"
```

| Library | Where it runs | Where types come from | Needed on the machine |
|---|---|---|---|
| C, Rust, Go | Sealed inside the program | Header files, or the library's source | Nothing |
| JavaScript | A helper on Node | TypeScript declarations | Node |
| Python | A helper on Python | Type hints | Python |
| Java | A helper on the JVM | Class files | Java |

**One interface, many bridges.** Every row above is a bridge behind one small
interface: load a library, call a function, hold and release a
handle, report a failure. Lidra code and the checker see only that interface, so
a bridge can be replaced, or a new language added, without changing a program.

**One file for a project.** `project.lid` lists what a program is built as and what it uses from
every language, which `lidra add` fetches. Underneath, each language's own installer picks the versions.

**A crash stays outside.** A C, Rust or Go library is compiled to WebAssembly and that is built
into the program: sealed, with its own memory, so a crash in it only gives back an error. What cannot
be sealed runs in a helper beside the program, as AWS's jsii does for Node [R3]. Node, Python and the JVM start
in the background with a program that can reach a call to them. An import can say `unsafe`, with a reason, to run a
native library directly: fastest, but a crash then ends the program. gRPC is for services
already running or on another machine.

What crosses to a library:

- **Values.** Numbers, text, lists and records are copied across. A value
  arrives exactly or the call fails; it is never quietly changed. Anything
  else stays in its own language and Lidra holds a handle to it.
- **Failure.** Every outside call can fail, a crash included, giving back a wrapped
  error such as `JSError`. A null becomes `None`, and a promise is waited for.
- **Types.** The tool writes a typings file for each library. Guesses are marked; the unknown is `Any`.

In trials, a call to a helper took 24–63 µs, and to a sealed library 0.05–5 µs.

**Intent of a library.** Lidra cannot see a library's reasons. It serves the goal of
the file that imports it, and each `rule` states what this program relies on, proved only as far
as its tests go. The tests run again whenever its version changes.

**Access of a library.** The import lists what a library is expected to reach,
but Lidra can hold only a sealed one to that: others can do whatever the
program can. Node can be told to refuse files and network, against
accidents only [R4]. A library in a helper is trusted code.

**Where a program runs.** The checker works this out from the imports and prints
it, naming the import: `native: yes. page: no, slugify needs Node (blog.lid:3). wasm: no, it has a Screen`.
A program that must stay portable declares it, and an import that
breaks this is an error.

**Being called.** `lidra export` turns a Lidra library into a package for another
language: the compiled library plus a small generated wrapper in that language.
The wrapper is needed because text and records are laid out differently in each
one. JavaScript gets the WebAssembly form when the library can have one, or a Node
add-on, which Node loads directly, when it cannot; the
others get a native library with C-style functions, which each can already
call. A Lidra library that itself uses Node or Java needs them on the caller's
machine.

**Publishing.** A library that its author has already sealed as a WebAssembly component can be
imported as it is, and needs no compiler of its language on the machine. Java has no tools for it yet [R6].

**Agent kit.** A Markdown agent file, a one-page guide, and examples opened on
demand. A mistake that repeats is answered, in order, by a better error
message, a line in the guide, an example, or a change to the language.

## Delivery phases

Each phase ends with something that runs.

1. **Hello world** in the terminal, as a native program, with goals and tests.
2. **Command-line calculator**: `app`, `state`, `action`, rules and choices.
3. **Full language**: every construct, designed as one set.
4. **Standard library**, written in Lidra where it can be. It ends with the
   calculator drawn in a browser, fed by the native program.
5. **Agent trial**: the kit, ten small tasks (G2), then the intent trial (G1).
6. **Other languages' libraries** (G6): packages, C and JavaScript; long tests; terminal views;
   shared types, pointers and MCP; then Rust, Go, Python and Java, and
   functions given to Go and Rust.
7. **WebAssembly output** (G5): one file for the command line, or a web page that needs no server.
8. **Being called**: Lidra libraries for C and JavaScript, then the others (G7).
9. **Straight to LLVM**: no Clang to install.
10. **Publishing**: packages written in Lidra, and libraries already sealed.
11. **Screens everywhere**: a window of its own, Android, iPhone, and then the
    system's own controls on computers.

If G1 fails, intent is reworked before phase 6.

## Key decisions and alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| Style | Functions plus `app` and `action` | Classes | A method can change hidden state, and a failure can leave it half changed; inheritance spreads behavior across files |
| | | Functions only | State is threaded through every call, and nothing lists the ways it changes. Models also drift to imperative code in functional languages: GPT-5 did so in 80–94% of cases studied [R1] |
| Numbers | Exact by default: `Int` and `Decimal`, with `Float` by name | Binary floating point by default | 0.1 + 0.2 should be 0.3 without anyone knowing why it might not be |
| Changing values | `const` everywhere, `var` only inside one function | Everything changeable; nothing changeable | Fixed values can be shared, worked out early and run side by side. A local `var` keeps loops simple and is invisible from outside |
| Shared data that changes | `Locked`, with a reason | Locks | A forgotten lock is invisible in the code |
| Errors | Given back and listed | Thrown | A throw is invisible where a function is called, so an agent misses it |
| Where intent lives | In the code, checked | Separate documents; comments | Documents drift; nothing checks comments |
| Amount of intent | Once per goal, inherited | Prose on every function | Paid everywhere, and mostly repeats the code |
| Source | Text files in Git | A database of code | Agents and people already have tools for text |
| Teaching models | Guide, examples, checker | Training a model | Works with existing models |
| Output | LLVM directly | WebAssembly first, native made from it | WebAssembly's sandbox stands between a program and ordinary libraries |
| | | C | Needs Clang installed, and C decides what debugging and tail calls can do |
| Other languages | Seal what compiles to WebAssembly; call the rest as published | Seal all | Java cannot yet, and many libraries would not fit |
| | | One Lidra output per platform, as Kotlin does | Kotlin code shared between platforms cannot use platform libraries [R5], so one program could not mix Node and Java |
| Where a library runs | Sealed, or in a helper, unless the import says `unsafe` | Directly inside the program | A crash there ends the program, and nothing can prevent that |
| Screens | Views, drawn by a layer that can be swapped: web pages first | Each system's own buttons first | No view names what draws it, so one program runs everywhere |
| Link to Node | JSON over a pipe | gRPC | In a trial of the same call, gRPC took about 140 µs against 38 µs, 60 ms to start against 24 ms, and added 35 packages |

## Open questions

1. Are the bars in G1 and G2 right?
2. Which Rust and Go library shapes can be wrapped automatically? Generic Rust
   code has no callable form until its types are chosen.
3. After a first release: should Lidra also hold a system's big picture and the
   approval of a design, as documents like this one do?
4. How do callbacks from a library into Lidra work?

## References

- R1: https://arxiv.org/html/2601.02060v1
- R2: https://nodejs.org/api/embedding.html
- R3: https://aws.github.io/jsii/overview/runtime-architecture
- R4: https://nodejs.org/api/permissions.html
- R5: https://kotlinlang.org/docs/multiplatform/multiplatform-add-dependencies.html
- R6: https://wasi.dev/languages
