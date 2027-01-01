---
prefix: TOOL
---
# Tool

Status: approved by the owner.

## Context and Design Philosophy

`lidra` is the one command an agent or person uses. What Lidra code means is in
the [language design](../language/language-design.md).

Its messages are the main way an agent learns Lidra, so each one says what is
wrong, where, how to fix it, and what the code is for.

## Commands

| Command | Does |
|---|---|
| `lidra check file.lid` | Reads the file, checks it, runs the tests a change could affect. `--all` runs every test |
| `lidra test file.lid` | Does what `check` does, and fails if a rule has no test. Its [options](../testlib/testlib-design.md) choose tests, watch, try more values and write reports |
| `lidra run file.lid words` | Checks, then runs the program, which is given every word after the file's name |
| `lidra run file.lid --on terminal` | The same, on that [layer](../terminal/terminal-design.md): `terminal`, `page`, `window`, `lines` or [`phone`](../phones/phones-design.md). An app that lists none [picks for itself](../window/window-design.md#when-an-app-names-no-place) |
| `lidra draw file.lid` | Prints the first screen of an app as a terminal shows it. `--columns 80` and `--rows 24` say how large |
| `lidra build file.lid` | Checks, then writes beside the file what [the project's file](../packages/packages-design.md) lists, or a native program |
| `lidra build file.lid --page` | Writes only that. The same goes for `--native`, `--wasm` and `--android` |
| `lidra debug file.lid` | Runs the program in a [debugger](../llvm/llvm-design.md) that shows Lidra's lines and values |
| `lidra debug --editor` | The same, for an [editor](../editors/editors-design.md) that starts it |
| `lidra build file.lid --debug` | Writes a native program for a debugger |
| `lidra cover file.lid` | Runs the tests, then lists what they never ran, or with `--break` what they would not notice, as the [coverage design](../coverage/coverage-design.md) says |
| `lidra intent file.lid` | Checks, then prints the modules with their goals, rules and choices |
| `lidra record file.lid name` | Runs the tests that use a [recording](../testing/testing-design.md) with its real service, and keeps what it says |
| `lidra speed file.lid` | Times each [`speed`](../testlib/testlib-design.md), beside its last time on this machine |
| `lidra guide word` | Teaches Lidra, or looks up one word, as the [kit design](../kit/kit-design.md) says |

Each of the others works on the file it is given and on every file that one imports.
`run` and `build` do everything `check` does first. A program with a failing test
does not run. A built program holds no tests, so starting it costs nothing extra.

**A rule without a test is never quiet.** A test counts only if it runs the code that keeps the rule. Deleting a test must not be a silent way
past a rule, and a half-written program must still run. So `run` and `build` warn
about every rule that no test proves, each time, even when nothing has changed,
and carry on. `test` reports the same rules as problems, for use where a gap must
stop the work, such as before a merge. A choice without a test is only listed by
`check`, because the reason behind a decision often cannot be tested.

**Only affected tests run.** Lidra remembers each test that passed, under a
fingerprint of everything that could change its result: the test, every function
it reaches, the version of any library those use, and the version of Lidra. When
the fingerprint is the same, the test is not run again. This is sound for Lidra
code because a function can reach nothing outside itself except through its
parameters, a test is given no such access, and tasks in a test take turns in the
same [orders](../race/race-design.md) each time. A library in another language
makes no such promise, so `--all` is there to run everything, for example before
a release.

A change to a function that everything uses still runs every test that reaches
it. Tests run side by side to shorten that.

```
$ lidra check hello.lid
OK: 1 module, 2 functions, 1 test (1 run)

$ lidra check hello.lid
OK: 1 module, 2 functions, 1 test (unchanged)

$ lidra run hello.lid
Hello, world!
```

## Messages

```
hello.lid:6:6: test failed
  test greeting("world") == "Hello, world!"
       ^
  greeting("world") gave "Hello world!"
  expected "Hello, world!"
  module Hello: Greet someone. The smallest useful program.
```

The first line has the file, line, position in the line and problem, and the line
itself follows with a mark under that position. The last gives the file's `module` or `app` and its goal,
when one could be read. Where the tool knows a likely fix, such as a close name,
a `try:` line gives it.

The first problem in how a file is written stops the reading. After that, every
problem is reported in one go, in line order, so an agent can fix them together.
Tests run only when there is nothing else wrong.

A program's own output goes to standard output and the tool's problems to
standard error. The exit code is 0 for success, 1 for a problem in the Lidra
file, and 2 when the tool itself could not work: a missing file, no Clang where it
is needed, or a command it does not know.

## Steps inside

```mermaid
flowchart LR
  F["file.lid"] --> R["Read"] --> A["Check the layout"] --> C["Check the meaning"] --> G["Write steps"] --> L["LLVM"] --> T["Run tests"] --> K["Work out fixed values"] --> P["Run or save program"]
```

Each step takes the previous step's result and gives a new one or a list of
problems. Tests are compiled into a separate program, which is skipped when no test needs
to run. Every fixed value a program uses is worked out by a small program of its own
and put in the finished one as data. Names from Lidra code get a prefix in the program, such as
`f_` for a function, so none can clash with a name of the runtime or each other. The program holds
only the parts of Lidra's runtime that it uses. Files on the way are temporary and removed afterwards. Fingerprints of
passed tests are kept in a `.lidra` folder beside the file, which is safe to
delete and does not belong in Git.

Text is stored with its length, so any character is safe. Memory is freed as the
[memory design](../memory/memory-design.md) says.

The tool is written in Rust with no outside packages. [Straight to LLVM](../llvm/llvm-design.md) says what
it holds to build programs, and when it needs Clang on the machine.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Written in | Rust | TypeScript; Go | One file to install with no runtime, and its types catch a forgotten case when the language grows. TypeScript would need Node on every machine |
| Tests before `run` | Those a change could affect | All, every time; only in `check` | An agent cannot run code that breaks a promise and miss it, and the cost follows the size of the change, not of the program |
| Rule without a test | `run` and `build` warn every time; `test` fails | `build` refuses; listed by `check` only | Refusing stops work that is half done. A list in one command goes unseen by an agent that uses the others |
| How tests run | Compiled, like the program | A separate interpreter | Two engines could disagree |
| How tests are built | Quickly (`-O0`); the program itself is made fast (`-O1`) | Both `-O1` | The tests of a program with a screen build in half a second instead of eight, and they run again after every change |
| Problems per run | All, after reading succeeds | First only | Fewer rounds for an agent |

## Open Questions & Future Decisions

### Deferred
1. `lidra why`.
