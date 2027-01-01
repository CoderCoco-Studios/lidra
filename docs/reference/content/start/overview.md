---
title: What is Lidra
summary: What Lidra is, the problem it answers, its main ideas shown in one whole program, what it compiles to, and how this documentation is organized.
---

Lidra is a small, statically typed programming language in which the reason for the code is part of the code. A file states what it is for, what must always hold and what was decided, and the `lidra` tool checks that the code still agrees. It compiles to native programs for Linux and Windows, to WebAssembly and to web pages, and it calls published libraries of JavaScript, Python, Java, Rust, Go and C as they are.

Lidra is written and read mainly by AI agents, with a person reviewing the reasons. It looks familiar on purpose: braces, infix operators, short names and one layout.

## The problem

An agent, or a new colleague, who changes a codebase can read what the code does. It cannot read what the code is for, what must never break, or which odd-looking parts are deliberate. Those answers sit in documents that drift or in somebody's head, so the one making the change guesses, and sometimes repairs a thing that was done on purpose.

Lidra moves those answers into the program, where a checker reads them:

| Word | States | Checked how |
| --- | --- | --- |
| A goal | What a file, function or type is for | Every file starts with one, on its `module` or `app` line |
| `rule` | What must always hold | Code says which rules it `keeps`, a test proves each one, and `lidra test` fails while a rule has no test |
| `choice` | What was decided, and what lost | Code says which choices it `keeps`, and `lidra check` lists a choice that no test proves |

Together these are a program's intent. Lidra has no comments: what a comment would say has a checked home in one of the three.

## One whole program

This is the file `bill.lid`. It is a complete program.

```lidra
module Bill "Split a bill so that nobody feels cheated."
  rule adds_up "The shares add up to the whole bill."
  choice first_pay_more "Leftover cents go to the first people. Rounding up lost: the table would overpay."

error NobodyPays "A bill needs at least one person."

fn split(cents: Int, people: Int) -> List<Int> fails NobodyPays
  keeps adds_up, first_pay_more
{
  if people < 1 { fail NobodyPays }
  const each = cents.quotient(people)
  const extra = cents.remainder(people)
  var shares: List<Int> = []
  for person in 1 to people {
    shares = shares.add(if person <= extra { each + 1 } else { each })
  }
  shares
}
test adds_up: split(cents: 1000, people: 3) == [334, 333, 333]
test first_pay_more: split(cents: 5, people: 2) == [3, 2]
test split(cents: 1000, people: 0) fails NobodyPays

fn run(terminal: system.Terminal) fails NobodyPays {
  for share in try split(cents: 1000, people: 3) { terminal.print("{share}") }
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    NobodyPays as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run bill.lid
334
333
333
```

| Part | Says |
| --- | --- |
| `module Bill "..."` | This file is the module `Bill`, and why it exists |
| `rule adds_up` | What must never break |
| `choice first_pay_more` | What was decided and what lost, so that nobody "fixes" it later |
| `fails NobodyPays` | Every error this function can give back |
| `keeps adds_up, first_pay_more` | The rule and the choice this function upholds |
| `test adds_up: ...` | The proof of that rule, on the line under the code |
| `main(terminal: system.Terminal)` | The program may print and read lines, and may reach nothing else. The system that starts it hands `main` the `system.Terminal`; [nine kinds of access](../guide/access.md#the-kinds-of-access) can be asked for this way |

`lidra intent` shows the reasons with the code and tests behind them:

```console
$ lidra intent bill.lid
module Bill: Split a bill so that nobody feels cheated.
  rule adds_up: The shares add up to the whole bill.
    kept by fn split
    proved by the test on line 19
  choice first_pay_more: Leftover cents go to the first people. Rounding up lost: the table would overpay.
    kept by fn split
    proved by the test on line 20
```

Change `person <= extra` to `person < extra`, and the message names the rule that broke, not only the line:

```console
$ lidra check bill.lid
bill.lid:19:1: test failed
  test adds_up: split(cents: 1000, people: 3) == [334, 333, 333]
  ^
  split(cents: 1000, people: 3) gave [333, 333, 333]
  expected [334, 333, 333]
  rule adds_up: The shares add up to the whole bill.
  module Bill: Split a bill so that nobody feels cheated.
...
```

Whoever made the change meets the reason at the moment it matters.

## The main ideas

| Idea | In short | Read more |
| --- | --- | --- |
| Intent is code | Goals, rules and choices are checked like the rest. There are no comments | [Intent](../guide/intent.md) |
| Functions, and one way to remember | Most code is plain functions. A program that must remember something is an `app`: its `state`, and the `action`s that are the only code able to change it. There are no classes | [Apps](../guide/apps.md) |
| Errors are given back | Never thrown. A function lists every error after `fails`, and a caller cannot ignore one | [Errors](../guide/errors.md) |
| Access is handed over | Code reaches the terminal, files, the network, the clock or chance only through a value that `main` was given and passed on | [Access](../guide/access.md) |
| Proof sits beside the code | A `test` follows what it tests and names the rule or choice it proves | [Testing overview](../testing/overview.md) |
| Arguments carry names | `split(cents: 1000, people: 3)` reads without looking anything up | [Functions and calls](../guide/functions.md) |
| Numbers are exact | `Int` and `Decimal` by default, so 0.1 + 0.2 is 0.3. `Float` is there by name | [Types](../guide/types.md#numbers) |
| Values do not change | A change makes a new value. Nothing is `null`: a value that may be missing is an `Option` | [Changing data](../guide/changing-data.md) |
| One layout | `lidra check` puts every file in the same form | [Layout and naming conventions](../guide/style.md) |
| Any library, one language | A library of another language is imported by its usual package name and called with Lidra syntax | [Using libraries from other languages](../interop/overview.md) |

:::why
Each of these removes something a reader would otherwise have to find out. A thrown exception is invisible where a function is called, a method can change hidden state, and a comment is checked by nobody. Lidra pays a few more words for intent and spends none on ceremony.
:::

### What Lidra leaves out

Classes and inheritance, null, exceptions, macros, global variables that change, two functions with one name, and conversions that could lose something without being asked for. [Coming from another language](coming-from.md) shows what stands in their place.

## What it compiles to

Lidra compiles straight to machine code through LLVM, which the `lidra` tool holds. Programs start fast, use no garbage collector, and need nothing installed beside them unless they import a library that runs on Node, Python or the JVM.

| You run | You get |
| --- | --- |
| `lidra build file.lid` | A native program for the system you are on: Linux on x64 or ARM64, or Windows on x64 |
| `lidra build file.lid --wasm` | One `.wasm` file for the command line of any system |
| `lidra build file.lid --page` | A folder that any web host can show as a page |
| `lidra build file.lid --android` | An app that Android phones install |
| `lidra export file.lid python` | A package that C, JavaScript, Python, Java, Rust or Go code can call |

An app with a screen describes its views once. The same description is drawn as a page in the browser, in a window of its own, with the system's own controls, as rows of characters in a terminal, or on a phone. [Where a program runs](../platforms/overview.md) covers each place, and [Screens overview](../screens/overview.md) the model.

`lidra check` works out where a program can run and prints it with every check:

```console
$ lidra check bill.lid
OK: 1 module, 3 functions, 3 tests (3 run)
native: yes. page: no, it has no Screen. wasm: yes.
```

Lidra 0.2.0 is tested on Linux and on Windows 11. It works, and it will still change in ways that break programs. [What works today](../project/stability.md) has the details.

## Who it is for

- **AI agents** that write and change code. The language is small enough to learn from one page, `lidra guide`, and the checker's messages say what to write instead. See [For AI agents](../agents/kit.md).
- **People who review what agents write.** Goals, rules and choices are sentences in plain language. `lidra intent` shows them without the code, and a changed rule is something you can see and judge.
- **Programmers who know another language.** Nothing here needs a new way of thinking: functions, records, loops and pattern matching, with a short list of things left out.

## How this documentation is organized

| Section | What it is for |
| --- | --- |
| Get started | Installing, a first program, a tour, a comparison with the language you know, and two programs built step by step |
| Language guide | Each part of the language, taught with examples: intent, values, functions, types, errors, apps, access, files and tasks |
| Language reference | The exact rules: grammar, static checks and run-time behavior of every construct. Start at [About the language reference](../reference/introduction.md) |
| Standard library | Every type and function that comes with Lidra, with its signature. Start at [Standard library overview](../library/index.md) |
| Screens | Apps with views: elements, layout, looks, motion, input and how a screen is tested |
| Platforms | Each place a program runs: terminal, browser, window, Android, WebAssembly, and how to hand a program to somebody |
| Other languages | Importing JavaScript, Python, Java, Rust, Go and C libraries, and exporting a Lidra library to them |
| Packages | The project file, packages written in Lidra, and publishing |
| Testing | Every form of test, stand-ins and mocks, recordings, coverage and race tests |
| The lidra tool | One page for each command, the checker's messages, and the files and variables the tool reads |
| For AI agents | The agent kit, the MCP server, and a one-page guide written for agents |
| Project | What works today, release notes, the license and how to contribute |

The guide teaches and the reference defines. Guide pages link to the reference page that states the rule in full, and reference pages link back to the guide page that explains it.

Every example in this documentation was run with Lidra 0.2.0, and every message shown is the tool's own.

## See also

- Next: [Install Lidra](install.md)
- [Your first program](hello.md)
- [A tour of Lidra](tour.md)
- [Intent: goals, rules and choices](../guide/intent.md)
- [What works today](../project/stability.md)
