# Tests and the tool

One command, `lidra`, checks your code, runs its tests and builds the program. Everything on this page works today, unless it is marked.

- [Commands](#commands)
- [A message from the checker](#a-message-from-the-checker)
- [Short tests](#short-tests)
- [Stand-ins for files, clock and network](#stand-ins-for-files-clock-and-network)
- [Long tests](#long-tests)
- [Mocks: made-up services and libraries](#mocks-made-up-services-and-libraries)
- [Code coverage](#code-coverage)
- [Testing extras](#testing-extras)
- [Race tests](#race-tests)
- [The agent kit](#the-agent-kit)
- [MCP](#mcp)
  - [Add tools to your own app](#add-tools-to-your-own-app)
  - [What the agent sees](#what-the-agent-sees)
  - [Three kinds of tool](#three-kinds-of-tool)
  - [Good to know](#good-to-know)
- [How code becomes a program](#how-code-becomes-a-program)
- [A program as WebAssembly](#a-program-as-webassembly)
  - [How the page works](#how-the-page-works)
  - [What a program can use](#what-a-program-can-use)
  - [Lidra tells you what fits](#lidra-tells-you-what-fits)
  - [Good to know](#good-to-know)
- [JavaScript libraries in web pages and .wasm files](#javascript-libraries-in-web-pages-and-wasm-files)
  - [Which libraries fit a browser](#which-libraries-fit-a-browser)
  - [Calling the browser from Lidra](#calling-the-browser-from-lidra)
  - [JavaScript as WebAssembly, with no engine](#javascript-as-webassembly-with-no-engine)
- [Linux, Windows and macOS](#linux-windows-and-macos)
  - [On Windows](#on-windows)
  - [Which systems a program runs on](#which-systems-a-program-runs-on)
  - [How it’s tested](#how-its-tested)
  - [Getting Lidra](#getting-lidra)
  - [Giving your program to someone](#giving-your-program-to-someone)
- [Straight to LLVM](#straight-to-llvm)
  - [What gets quicker](#what-gets-quicker)
  - [Finding a mistake](#finding-a-mistake)
  - [Functions that call each other](#functions-that-call-each-other)
  - [How the compiler’s code will look](#how-the-compilers-code-will-look)
  - [The order](#the-order)

## Commands

| Command | Does |
| --- | --- |
| `lidra check app.lid` | Finds problems, tidies the layout, runs the tests your change could affect |
| `lidra test app.lid` | The same, and fails if a rule has no test |
| `lidra run app.lid` | Checks, then runs it. Words after the name go to the program |
| `lidra debug app.lid` | Runs it in a debugger that shows Lidra’s lines and values |
| `lidra build app.lid` | Makes what `project.lid` lists, or a native program you can hand to someone |
| `lidra build app.lid --android` | Makes only an app that Android phones install |
| `lidra export prices.lid js` | Makes a package for another language, on the Other languages tab |
| `lidra intent app.lid` | Shows the goals, rules and choices, and the code and tests behind each. It also names the mocks, swaps and recordings that those tests use |
| `lidra record app.lid bank` | Saves what a real service says, for tests to use |
| `lidra cover app.lid` | Lists the code that no test ran |
| `lidra mcp` | Lets an AI app use the tool |
| `lidra guide` | Teaches Lidra in one page |
| `lidra guide List` | Everything a type can do. Works for any word, such as `Button` or `while` |
| `lidra guide todo` | A whole example program |
| `lidra add`, `remove`, `update` | Packages, on the Other languages tab |
| `lidra publish` | Shares your code as a package, on the Other languages tab |
| `lidra version`, `upgrade` | Says which Lidra you have, or takes the newest |

A program with a failing test does not run. Add `--all` to `check` or `test` to run every test, not only the affected ones.

## A message from the checker

```
hello.lid:6:6: test failed
  test greeting("world") == "Hello, world!"
       ^
  greeting("world") gave "Hello world!"
  expected "Hello, world!"
  goal Hello: Greet someone. The smallest useful program.
```

It gives the file, line and position, what went wrong, and what the code is for. A `try:` line shows a likely fix.

## Short tests

They sit right under the code.

| Test | Passes when |
| --- | --- |
| `test label(1) == "item"` | It is true |
| `test adds_up: ...` | The same, and it proves that rule |
| `test read_days("soon") fails BadLine("soon")` | It gives that error |
| `test after [more()] count == 1` | It is true after those actions |
| `test typing ["2", "+ 3"] shows ["2", "5"]` | A typed app answers like that |
| `test doing [Press("More")] shows ["Count: 1"]` | The screen shows that |
| `test for any count: Int { ... }` | It is true for 100 made-up values, odd ones included |
| `test { ... }` | Every check in it is true |

## Stand-ins for files, clock and network

A test makes its own, so nothing real is touched.

```
test {
  const files = Files.mock()
  save(files, name: "list.txt")
  files.read_text("list.txt") == "Milk"
}
```

`Clock`, `Network`, `Terminal`, `Random`, `Settings`, `Programs` and `Screen` have one too.

## Long tests

They live in their own file, beside the program: `bill.tests.lid` for `bill.lid`. They run when you check, test or run the program.

```
tests for Bill

test fn dinner(people: Int) -> List<Int> { split(cents: 1000, people) }

test adds_up {
  step "three people share a dinner" {
    const shares = dinner(3)
    shares.sum() == 1000
  }
  step "the first person pays the extra cent" {
    shares == [334, 333, 333]
  }
  step "a fourth person joins" {
    dinner(4) == [250, 250, 250, 250]
  }
}
```

- **A step** has a name. If one fails, the message shows which steps were fine and which didn’t run.
- **A `test fn`** holds what several tests share. Only tests can call it.
- **Sharing between files.** Put `export` before a `test fn`, and write `import dinner from tests Bill` in the other tests file.

**Running the whole program.** `main.start` runs the real `main`, and the test uses it the way a person would. This one closes a to-do app and opens it again:

```
tests for TodoScreen

test nothing_lost {
  const files = Files.mock()
  const first = main.start(files)
  step "Ann adds a task" {
    first.do(Type(into: "New task", text: "Milk"))
    first.do(Press("Add"))
    first.shows("Task 1: Milk")
  }
  step "she closes the app and opens it again" {
    first.close()
    const again = main.start(files)
    again.shows("Task 1: Milk")
  }
}
```

| Write | Does |
| --- | --- |
| `first.do(Press("Add"))` | One step. Also `Type`, `Enter` and `Back`, `Say("add Milk")` for a typed line, and `Wait(5.minutes)`, which takes no real time |
| `first.shows("Task 1: Milk")` | Asks if that line is on the screen. `first.read()` gives every line |
| `first.ask(request)` | Sends a request to a program that is a server, and gives its answer |
| `first.close()` | Closes the program |
| `first.ended()` | `None` while it runs. After that, its exit code and what it printed |

Anything you don’t give to `main.start` is an empty mock. If a check fails, the message shows what was on the screen.

## Mocks: made-up services and libraries

A mock service is a small server that remembers. This bank lives in `payments.tests.lid`:

```
export mock Bank at "https://bank.example.com" {
  state paid: List<Payment> = []

  action answer(request: Request) -> Answer {
    const asked: Payment = Json.read(request.body.to_text())
    const known = paid.any(fn(old) { old.order == asked.order })
    if not known { paid = paid.add(asked) }
    Answer.text("paid")
  }
}
```

This test runs the whole shop against that bank, which breaks in every way it can:

```
tests for Shop

import Bank from tests Payments

test paid_once: for any trouble: Trouble {
  const bank = Bank()
  const shop = main.start(net: Network.mock(services: [bank]))

  step "the bank has a bad day, and Ann presses Pay" {
    bank.becomes(trouble)
    shop.do(Press("Pay"))
    bank.paid.count <= 1
  }
  step "the bank is well again, and Ann presses Pay if it is there" {
    bank.becomes(Fine)
    if shop.shows("Pay") { shop.do(Press("Pay")) }
    shop.shows("Thank you!")
    bank.paid.count == 1
  }
}
```

| To stand in for | Write |
| --- | --- |
| A remote service | `mock Bank at "https://bank.example.com" { ... }` |
| A library in another language | `mock Post for js "nodemailer" { ... }`, then `swap js "nodemailer" with post` in the test |
| A function of your own | `swap price_today with fn(_) { 4.50 } "why"` |
| Files, clock, network | `Files.mock(...)` and the others |

**Trouble** a service or a library can have: `Fine`, `Slow`, `Broken`, `Down`, `Silent`, `AnswerLost`. The last one did the work, but the answer never came.

- **Nothing real by accident.** A library that can reach the internet must be mocked, unless the import says why the real one is safe: `test real "why"`.
- **No cheating.** A test can’t swap the function it is meant to prove.

**Recordings.** A mock written from memory can be wrong. So Lidra can save what the real service says, and hold the mock to it.

```
test tells_truth {
  const real = Recording(name: "bank", at: "https://bank.example.com", keys: ["BANK_KEY"])
  const net = Network.mock(services: [real])
  balance(net, key: "\{BANK_KEY\}") == 10
}
```

1. `lidra record shop.lid bank` runs this test against the real bank, and saves the answers in `recordings/bank.json`.
2. From then on the test answers from that file. Only `lidra record` reaches the real bank.
3. `mock Bank at "https://bank.example.com" like "bank" { ... }` ties the mock to the file. If its answers have another status or shape, the check fails.

The file never holds the key itself, only its name, `BANK_KEY`.

## Code coverage

`lidra cover` answers three questions, each harder than the one before.

| Question | How Lidra knows |
| --- | --- |
| Does every rule have a test? | From the names in the code |
| Did the tests run the code? | It counts, each time tests run |
| Would the tests notice if the code were wrong? | `lidra cover --break` changes one line at a time and sees if a test fails |

This is part of the report for the to-do sample:

```
Rules     3 of 3 have a test that runs the code that keeps them
Lines     77%    27 of 35
Branches  51%    17 of 33

Never run:
  todo.lid:32 action clear
    Nothing here gives it a reason. Test it, or remove it.
  todo.lid:65 fn load
    line 69: FileError as problem => fail problem
```

A branch is one way that a line can go, such as each side of an `if`.

**Why the third question matters.** In the to-do app with buttons, changing `task.id == id` to `task.id != id` made finishing one task finish all the others. All 8 of its tests still passed. `--break` finds gaps like that, so the sample now has a ninth test.

- **A rule counts as proved** only if its own tests run the code that keeps it. Otherwise `lidra test` fails and names the function, and `lidra intent` says `not proved` beside the rule.
- **The report is a list of places,** such as an action no test ever runs. The percentage comes second.
- **There is no required percentage** unless you ask: `lidra test --lines 90`.
- **Code that can’t be tested** says so, with a reason: `untested "why"`.
- **Other forms:** only the code you changed (`--changed`), a web page (`--page`), or a report file for other tools (`--lcov`).

## Testing extras

| To do this | Write |
| --- | --- |
| Get ready-made data | `Order.mock(id: OrderId("A-100"))` |
| Compare with a saved result | `test receipt(sample) == saved("receipt")` |
| Time something | `speed "a year of orders" { totals(year) }` |
| Skip a test, with a reason | `test paid_once skipped "why" { ... }` |
| Run only some tests | `lidra test shop.lid paid_once` |
| Run tests at every save | `lidra test --watch` |

- **Ready-made data** fills in every field you leave out with a plain value that keeps the type’s rules. It only works in a tests file.
- **A saved result** is a text file, `saved/receipt.txt`. `lidra test shop.lid --save receipt` writes it. If the result changes later, the message shows which lines differ.
- **A skipped test** is listed each time, with its reason. It proves nothing, so its rule still needs another test.
- **Speed** is timed with `lidra speed shop.lid`, which also shows the last time. It never fails a test.

`lidra test` can also try more made-up values (`--tries 20000`) and write a report for build servers (`--junit report.xml`).

A test still running after ten seconds fails as stuck. `--limit 60.seconds` gives it longer.

## Race tests

Two different mistakes are called a race.

| Kind | What goes wrong | In Lidra |
| --- | --- | --- |
| **Data race** | Two tasks touch the same memory at the same moment, and one of them changes it | Lidra code can’t have one. A library in another language can |
| **Unlucky order** | Each step is right, but another task gets in between two of them | Can happen, so tests look for it |

This code has an unlucky order. Ana and Ben can both see the last free seat before either of them takes it.

```
fn buy(sold: Locked<List<Text>>, name: Text) keeps never_oversold {
  if sold.value.count < seats {
    sold.change(fn(all) { all.add(name) })
  }
}
```

On real threads the seat was sold twice only about 30 times in 20,000, so you could run the program for weeks and not notice.

So Lidra runs the test again with the tasks in other orders. When one fails, the message shows that order step by step:

```
tickets.lid:24:3: test failed in one order of its tasks
    sold.value.count == 1
    ^
  sold.value.count gave 2
  expected 1
  1  buy(sold, name: "Ana")  line 11  looks at sold
  2  buy(sold, name: "Ben")  line 11  looks at sold
  3  buy(sold, name: "Ben")  line 12  changes sold
  4  buy(sold, name: "Ana")  line 12  changes sold
  repeat it: lidra test tickets.lid never_oversold --order 2
  rule never_oversold: No more tickets are sold than there are seats.
```

The fix is to look and change in one step, with the `if` inside `sold.change`.

| Command | Tries |
| --- | --- |
| `lidra test` | Up to 100 orders for every test with tasks, always the same ones. You don’t have to ask |
| `lidra test --race` | 10,000 new orders each time. It also watches libraries for data races |

**Libraries with `--race`.** Some can’t have a data race, so they need no watching.

| Library | Data race? | What Lidra does |
| --- | --- | --- |
| Sealed, or JavaScript | Can’t have one | Nothing |
| C, from source | Can | Builds it with a race detector. A race fails the test. Not on Windows, which has no such detector |
| A ready-built `.so` | Can | Watches it with a tool called Valgrind, on Linux only. A race is a warning, since Valgrind is sometimes wrong |

At the end it lists each library, and says why if it could not watch one.

Passing doesn’t prove that no order fails, unless Lidra could try them all. `lidra intent` then says `every order` beside the rule.

## The agent kit

No AI model has been trained on Lidra, so the tool teaches it.

| Part | Is |
| --- | --- |
| `lidra guide` | The language on one page |
| `lidra guide screens` | A second page, for programs with buttons |
| `lidra guide tests` | A third page, for long tests, mocks and coverage |
| `lidra guide packages` | A fourth page, for using and sharing Lidra packages |
| `kit/lidra-author.md` | The steps an agent follows, and when to stop and ask you |

In one trial, ten Claude agents new to Lidra did one small task each, with only the guide. All ten passed. In another, no agent broke a rule when the rules were in the code, and 4 of 10 did when they were taken out. Both trials were small.

## MCP

MCP is the common way for AI agents to call outside tools. An agent can use the `lidra` tool through it, and it can use an app that you wrote in Lidra.

**The tool.** `lidra mcp` lets an AI app use Lidra in one folder. In Claude Code, for example, run `claude mcp add lidra -- lidra mcp` in your project.

| The agent can | It gets |
| --- | --- |
| `guide` | The page that teaches Lidra, or one word of it |
| `intent` | The goals, rules and choices, to read before a change |
| `check`, `test` | OK, or each problem with its place and how to fix it |
| `run` | What the program printed. It is stopped after 30 seconds, unless the agent asks for longer |

It refuses files outside the folder. A program that runs can still do whatever its `main` asks for, so let your AI app ask you before `run`.

### Add tools to your own app

A **tool** is one thing that an AI agent may do in your app. You make one from a function or an action that you already have. This example is a list of chores.

**1. Write the app as usual.** Nothing here is about MCP yet.

```
goal Chores "Remember what has to be done at home."
  rule named "A chore has a name."

app Chores for Chores
  state open: List<Text> = []

error NoName "A chore needs a name."

action add(chore: Text) fails NoName
  keeps named
{
  if chore.trimmed().is_empty() { fail NoName }
  open = open.add(chore)
}

fn find(chores: Chores, word: Text) -> List<Text> {
  chores.open.filter(fn(one) { one.contains(word) })
}

fn show(chores: Chores) -> Text { chores.open.join("\n") }
```

**2. List the tools in `main`.** Ask for `Agents`, and give each tool a `why`. The agent reads the `why` to pick a tool.

```
fn main(agents: Agents, files: Files) fails FileError, BadJson {
  agents.run(
    tools: [
      Tool(do: add, why: "Put a chore on the list."),
      Tool(do: find, why: "Find open chores that have a word in them."),
    ],
    show,
    start: try load(files),
    save: fn(chores) {
      try files.write_text(name: "chores.json", text: Json.write(chores.open))
    },
  )
}
```

`load` is a function of yours that reads the saved list. `start` and `save` work as they do for `terminal.run`.

**3. Test it.** `asking` calls the tools as an agent would, with no AI and no network.

```
test named: asking [add("Cook"), add(" "), find("Co")] shows [
  "Cook",
  "A chore needs a name.",
  "[\"Cook\"]",
]
```

**4. Connect it.** Build the app, then tell your AI app where it is. For Claude Code:

```
lidra build chores.lid
claude mcp add chores -- /full/path/to/chores
```

The AI app starts the program by itself whenever it needs it.

### What the agent sees

Lidra writes this from your code, so you never describe a tool twice:

| The agent gets | From your code |
| --- | --- |
| `add`, and that it needs a text called `chore` | The action’s name and inputs |
| “Put a chore on the list. A chore has a name.” | The `why`, then every rule that the action `keeps` |
| “Remember what has to be done at home.” | The goal |
| That `find` only reads | Lidra’s own check of the code |
| “A chore needs a name.” | The error, so the agent can try again |

### Three kinds of tool

| You list | A call does |
| --- | --- |
| An action, such as `add` | Changes the app, saves, and answers with `show` |
| A function whose first input is the app, such as `find` | Answers from the app as it is now. The agent never sees that input |
| Any other function | Answers with its result |

A function that needs access, such as `Files`, is wrapped. The agent then sees only `name`. Here `notes` is `files.inside("notes")`, so it can read nothing outside that folder:

```
Tool(
  do: fn(name: Text) { try note(files: notes, name) },
  name: "note",
  why: "Read one of the tea notes.",
)
```

### Good to know

- **Only the list counts.** An agent can’t call anything that isn’t in it, so leave out what only a person should do.
- **No `app`?** Write `agents.serve(tools: [...])`, with no `show`, `start` or `save`.
- **A person and an agent can use the same program.** Check the words it was started with:

```
if settings.words == ["mcp"] {
  agents.run(tools, show, start, save: keep)
} else {
  terminal.run(read, show, start, save: keep)
}
```

Then connect it with the word `mcp` at the end: `claude mcp add chores -- /full/path/to/chores mcp`.

**Left for later:** a person and an agent using the same running app together, and using other programs’ MCP tools from Lidra.

## How code becomes a program

1. Lidra reads the file and checks the layout.
2. It checks names, types, reasons and access.
3. LLVM, which is inside the tool, turns that into a native program.
4. It runs the tests. The program runs only if they pass.

## What `lidra build` makes

You say once, in a file beside your program, what the project builds. After that, `lidra build todo.lid` makes all of it, with no flags.

### The file

It is `project.lid`, which also lists the libraries your program uses:

```
project Todo
  app "com.example.todo" 1.2.0
    name "To do"
    icon "art/icon.png"
  builds native, page, android
  needs node 22.13
  js "slugify" 1.6.6
```

| After `builds` | You get |
| --- | --- |
| `native` | A program for the computer you build on |
| `linux`, `mac`, `windows` | The same, and `lidra check` refuses what can’t work on the systems you name |
| `page` | A folder that any web host can show |
| `wasm` | One `.wasm` file, for a command-line program |
| `android` | An app for Android phones. It needs the `app` line |

### Good to know

- **No file, or no `builds` line?** You get a program for your computer.
- **A flag replaces the line for one build.** `--page` makes only the page, and `--native` only the program for your computer. `--wasm` and `--android` work the same way.
- **All or nothing.** `lidra check` looks at everything in the line. If one can’t be built, it names the line of code in the way, and `lidra build` writes nothing.
- **Windows programs are built on Windows, and Linux ones on Linux.** Lidra says which ones are left to build elsewhere.
- **Only `page` in the line?** Then `lidra run` opens an app that names no place in the browser, not in a window. `--on` still picks another.

## A program as WebAssembly

The same Lidra code can become a native program, a web page that opens from a link, or one file that runs on every system. Nothing changes in the language.

| Command | Does |
| --- | --- |
| `lidra build calculator.lid --page` | Writes a folder, `calculator_page`, that any web host can give out |
| `lidra build word_count.lid --wasm` | Writes one file, `word_count.wasm` |
| `lidra run calculator.lid --on web` | Shows the built page on your machine |
| `lidra test word_count.lid --wasm` | Runs the tests as WebAssembly too, and says which differ |

|  | `--page` | `--wasm` |
| --- | --- | --- |
| For | A program with a `Screen` | A command-line program |
| Runs in | A browser, on phones too | Wasmtime, Node and similar tools |
| Is | A folder of plain files. It needs no server of its own | One file |
| Several tasks | Take turns. Waiting happens at the same time | One after another |

### How the page works

The whole program runs inside the browser:

- **The page** draws, and hears clicks. It and your program send each other messages.
- **Your program** runs in a worker of its own.
- **Its private files** are kept by the browser.
- **The internet** is asked by your program, through the browser.

**JavaScript changes the page, and WebAssembly does everything else.** Lidra brings the JavaScript part itself, so you write only Lidra.

The page stays quick while your program works out something long, because the program has a worker of its own. In a trial, the calculator ran this way in Chrome with no native program behind it.

**Browsers it needs:** Chrome 137, Firefox 153 or Safari 27, or newer. An older one shows a page that says so.

### What a program can use

|  | `--page` | `--wasm` |
| --- | --- | --- |
| Values, dates, errors, rules | The same | The same |
| `Clock`, random numbers | Yes | Yes |
| `Terminal` | Prints to the browser’s console | Yes, without terminal views |
| `Screen` | Yes, all of it | No |
| `Files` | A private folder that the browser keeps for the page | Only the folders you allow when you run it |
| `Network` | Yes, to sites that let web pages ask them | No |
| `Queue`, and jobs beside a screen | Yes | No |
| Serving, other programs, MCP | No | No |
| C, Rust and Go libraries | Sealed inside | Sealed inside |
| JavaScript libraries (see below) | Those that fit a browser | Those that can be compiled |
| Python and Java libraries | No | No |

### Lidra tells you what fits

`lidra check` says where a program can run, and which line is in the way:

```
OK: 3 goals, 12 functions, 9 tests
native: yes. page: no, sharp needs Node (blog.lid:3). wasm: no, it has a Screen
```

Must a program always work as a page? Say so in `project.lid`, and `lidra check` then refuses anything that breaks it. `lidra build` makes the page with no flag:

```
project Blog
  builds page
```

### Good to know

**In a page:**

- Loading the page again starts the program anew. Save what should last.
- If `Network` is limited to some sites, a redirect gives an error, because it could lead to another site.

**With C, Rust and Go libraries:**

- A crash in one gives an error, and the program goes on.
- They run slower than in a native program. One loop took 2.8 times as long in a trial.
- One that needs the internet, other programs or a helper can’t be sealed inside. `lidra check` names its line.
- `unsafe` puts a C library straight into the program. Rust and Go libraries stay sealed all the same.
- The first build with a Go library takes a minute or more. Later builds are quick.

**With `lidra test --wasm`:** your JavaScript libraries run as they will in the page or the file. Tests that use a Python or Java library are left out, and counted. Tests that mock one do run. Tests with tasks need Node 24 or newer.

## JavaScript libraries in web pages and .wasm files

You import a JavaScript library the same way everywhere, and Lidra picks what runs it:

```
import slugify from js "slugify" for Blog
```

| You build | What runs the library |
| --- | --- |
| `lidra build blog.lid` | Node |
| `lidra build blog.lid --page` | The browser’s own JavaScript engine |
| `lidra build blog.lid --wasm` | Nothing extra: the library itself becomes WebAssembly |

### Which libraries fit a browser

Lidra finds out by itself. It puts the library together as for a browser, with esbuild, a tool like webpack. That shows which parts of Node it needs. Then it loads the library with only what a browser gives it, which shows what else is missing. In a trial, 31 of 36 well-known packages fitted:

| Fits | Needs Node | Needs to be on the page itself |
| --- | --- | --- |
| lodash, zod, dayjs, axios, marked and 26 others | sharp, express, pg, commander | jQuery |

`lidra check` names the import and what it needs:

```
native: yes. page: no, resize needs Node's child_process and fs (photos.lid:4).
```

Some libraries only ask for something missing in one certain call. That call then fails with a `JSError` that says what is missing. `lidra test --wasm` finds these, if a test makes that call.

**The internet** is out of a library’s reach in a page, unless an import says `access Network`. One such line counts for all JavaScript libraries of the program.

**A Lidra function that you give a library** can’t wait there, for time or for the internet. The call then fails with a `JSError` that says so.

In a page, libraries run beside what you see, so they can’t change it. The next part is for those that must.

### Calling the browser from Lidra

A library that has to be on the page itself says so with `access Browser`:

```
import confetti from js "canvas-confetti" for Orders
  access Browser

fn cheer() fails JSError { try confetti() }
```

The browser’s own functions work the same way. You write `browser:` in place of a package:

```
import get_item, set_item from js "browser:localStorage" for Orders
  access Browser
```

Then you call them like any Lidra function:

```
fn keep(name: Text) -> Text fails JSError {
  try set_item(key: "name", value: name)
  (try get_item("name")) else "nothing"
}
```

When you build the page, such an import becomes a small piece of JavaScript, bundled with the page’s other JavaScript. Your own Lidra code is still WebAssembly, and calls it.

1. Your program calls the function, like any other.
2. It runs on the page, in the browser.
3. Your program waits for the answer, and other tasks go on.

This works wherever a browser draws your `Screen`, so with `lidra run` too. A call takes about 50 µs.

**Limits:**

- Such a library can reach the whole page and the internet. That is why the import has to say it.
- A Lidra function that you give it can be told what happened, but can’t give a value back.
- It needs a browser, so it doesn’t work in a terminal or in a `.wasm` file.
- It was tried in Chromium only.
- A chart or a map gets a place of its own instead, with a view that a package brings. Those are on the [Screens](screens.md) page.

### JavaScript as WebAssembly, with no engine

In a file for the command line, a tool called Porffor turns the library into C ahead of time, and Lidra builds that into your file.

|  | Compiled into the file | In Node |
| --- | --- | --- |
| 135 calls of 16 well-known packages | 123 right | All right |
| A loop of 20 million steps | 0.33 s | 0.12 s |
| Added to your file | 0.8 to 20 MB. For marked, 4.7 MB | Nothing |

**What went wrong in the other 12 calls:** six gave an error, such as dayjs adding a month to a date. The other six were for crypto-js, which couldn’t be built. No call gave a wrong value.

`lidra check` names a library that doesn’t fit, and tells you when no test calls one. `lidra test --wasm` runs your tests with the compiled one, and shows a call that only fails there:

```
next() gave back JSError:
this is only so as WebAssembly: it passes in a native program
```

**Limits:**

- Porffor is still an early version. Lidra keeps to one version of it, and takes a newer one only when these packages do no worse.
- A library that writes code while it runs, such as ajv, can’t work.
- There is no internet in a `.wasm` file, and no `fetch`, `URL` or `Headers`.
- A library’s dates are in UTC there.
- The first check takes 5 to 50 seconds for each library. After that it is remembered.
- Node 22 can crash while it runs such a file. Start it with `node --no-turbo-fast-api-calls`, or use Node 24.
- It hasn’t been tried on Windows yet.

A web page keeps using the browser’s engine. It is already there and faster, and the page stays small.

## Linux, Windows and macOS

**Lidra runs on Linux and on Windows 11.** The same program gives the same answers on both. macOS is built, but not promised yet.

| System | State |
| --- | --- |
| Linux, on ordinary PCs and servers (x64) | Works |
| Windows 11, on ordinary PCs (x64) | Works. Its tests pass on a rented Windows machine. On a real PC, all 17 examples pass with nothing else installed |
| macOS 15 or newer, on Apple silicon | Built, and its quick tests passed once. Lidra says there that it isn’t tested yet |

### On Windows

- **Your program is an ordinary `.exe`.** It needs nothing installed, except a runtime such as Node when a library uses it.
- **Libraries of all six languages work.** One exception is a C library taken `from system`, because Windows has no shared place for those.
- **To build programs**, you need nothing but the `lidra` tool. Clang is only for programs that import C, Rust or Go libraries: `winget install MartinStorsjo.LLVM-MinGW.UCRT`. Sealed libraries need a few more tools, and `lidra check` names what is missing.
- **File names** are written with `/`, as everywhere. A name that Windows can’t hold, such as `con`, gives a `FileError` there.

### Which systems a program runs on

`lidra check` tells you when something is in the way:

```
native: linux, mac. not windows: c "zlib" is not there (shell.lid:5).
```

If your program must run on all three, say so in `project.lid`. Then the check refuses anything that can’t:

```
project Shell
  builds linux, mac, windows
```

### How it’s tested

| When | What is tested |
| --- | --- |
| Every change | All tests, on Linux |
| Once a day, if something changed | A quick set, on Windows |
| Before a release | All tests, on Linux and Windows. Then a person tries it for 10 minutes on a real PC |
| Only when a person starts it | macOS |

GitHub rents out the Windows machine. A quick set costs about 20 cents, so at most about 6 dollars a month. GitHub’s free plan includes 12 dollars a month.

### Getting Lidra

One line in a terminal installs Lidra. You don’t need to be an administrator, and nothing else has to be installed first.

**The address works once version 0.1 is public.** The installer itself is built.

| System | Line |
| --- | --- |
| Linux | `curl -fsSL https://github.com/CoderCoco-Studios/lidra/releases/latest/download/install.sh \| sh` |
| Windows, in PowerShell | `irm https://github.com/CoderCoco-Studios/lidra/releases/latest/download/install.ps1 \| iex` |

- The installer also tells your terminals where `lidra` is, so open a new one afterwards. On Linux it adds one line to the file that your shell reads, such as `~/.bashrc`.
- `lidra version` says which one you have.
- `lidra upgrade` takes the newest. If anything goes wrong on the way, the old one stays.
- Lidra is open source under the AGPL: whoever hands out a changed Lidra has to share its code too. **Programs you write in Lidra are yours,** and their code can stay private.

### Giving your program to someone

macOS blocks a program that was downloaded in a browser until the person allows it. Windows shows a warning. Only a paid certificate changes that: 99 dollars a year for Apple, about 10 dollars a month for Microsoft.

Lidra works without one. If you have one, `lidra build shop.lid --sign` uses it. This was tried only with stand-ins for the signing tools, not with a real certificate.

**Left for later:** building a Windows program on a Mac, Macs with Intel, and ARM machines with Linux or Windows.

## Straight to LLVM

LLVM is the part of Clang that makes machine code. It is inside the `lidra` tool, with the linker and the C code that every program needs. So nobody installs Clang to write Lidra.

**The price:** the tool is 116 MB, or 39 MB as a download. Before, it was 14 MB, or 5 MB.

**Clang is still needed** for programs that import C, Rust or Go libraries, for `lidra export`, and where `--race` watches libraries. A tool that you build yourself with plain `cargo build` uses Clang for everything.

### What gets quicker

|  | Through C and Clang | With LLVM inside |
| --- | --- | --- |
| Checking and testing `calculator_screen` after a change | 0.9 s | 0.3 s |
| Building it to keep | 14.5 s | 2.2 s |
| Running lists and whole numbers | 0.18 s | 0.17 s |
| Running texts and maps | 0.54 s | 0.27 s |
| Running `Decimal` sums | 1.19 s | 0.16 s |

Both tools were timed on the same Linux machine, on December 28, 2026.

### Finding a mistake

`lidra debug shop.lid` runs your program in a debugger, GDB or LLDB, whichever is installed. It stops at a line of Lidra, and shows values as Lidra writes them:

```
lidra debug shop.lid
(gdb) break shop.lid:7
(gdb) run
total (items=[Item(name: "Tea", price: 2.5)], stock=["Tea": 3], note=Some("hi")) at shop.lid:7
```

- Every kind of value is shown: numbers, texts, records, lists, maps, sets and options.
- A text or list is let go after its last use. The debugger then says that there is no value here.
- If you have both debuggers, `LIDRA_DEBUGGER=lldb` picks one.
- For the debugger of an editor, build with `lidra build shop.lid --debug`. It shows the parts of a record by name.
- `lidra run` and `lidra test` can be stopped too, by a debugger that starts them.

It was tried on Linux with both debuggers, and on Windows with LLDB, which comes with the Clang that Lidra asks for there. It was not tried on macOS.

### Functions that call each other

When `recursive` functions call each other as their last step, those calls do not count toward the depth limit of 10,000. They can go on for as long as they need.

**Not tried yet:** a tool with LLVM inside on macOS or on ARM machines.
