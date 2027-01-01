---
title: The agent kit
summary: What an AI agent reads to write Lidra it has never seen: the guide inside the tool, its pages, lookups and examples, and the agent file.
---

No AI model has been trained on Lidra. The agent kit is what an agent reads so that it can work in Lidra all the same: a guide of one page, more pages and a reference that it opens on demand, whole example programs, and a short agent file with the steps to follow. The checker does the rest of the teaching, one message at a time.

The kit is inside the `lidra` tool. `lidra guide` prints it, so an agent that finds a `.lid` file and the tool has everything it needs, on any machine and in any harness. You use this page when you set up an agent to write Lidra, or when you want to know what the agent was told.

:::why
An agent pays for every word it reads, on every task. So the guide holds only what an agent would get wrong without it, and whatever a message from the checker can teach at the moment it matters is left to that message. The guide lives in the tool, not in one harness's folder, so that it always fits the version of the tool that checks the code.
:::

## What is in the kit

The kit is the folder `kit` of Lidra's repository. The tool carries every file of it except the agent file.

| File | Printed by | What it is for |
|---|---|---|
| `kit/guide.md` | `lidra guide` | The language on one page: the commands, a whole program, an app, the rules of the language, and a table of habits from other languages. It is at most 7,000 bytes, which is under 2,000 tokens |
| `kit/screens.md` | `lidra guide screens` | A second page, for programs with a screen: views, elements, looks, and tests that press buttons |
| `kit/tests.md` | `lidra guide tests` | Long tests in a tests file, mocks of services and libraries, and how to tell whether the tests are enough with `lidra cover` |
| `kit/libraries.md` | `lidra guide libraries` | Calling libraries of JavaScript, Python, Java, Rust, Go and C |
| `kit/packages.md` | `lidra guide packages` | Using and making packages written in Lidra |
| `kit/typings-agent.md` | `lidra guide typings` | Steps for any model, or a person, to settle the types of a library that Lidra had to guess |
| `kit/notes.txt` | `lidra guide <word>` | One short note for each word of the language and for each library name whose declaration does not say enough, such as how a `Queue` is made |
| `kit/lidra-author.md` | Not printed | The agent file: the steps an agent follows, and when it stops and asks the owner |

Every block of code in the guide and in its pages on screens, libraries and tests is a whole program that Lidra's own tests check and run, so the kit cannot teach something that the checker refuses (`KIT-003`).

## The guide

`lidra guide` prints the guide and exits with status 0. It needs no file and no other tool.

```console
$ lidra guide
# Lidra in one page

Lidra is a small typed language where the reason for the code is part of the code.
Trust this page and the checker, not habit.

    lidra check file.lid    fix what it says and run it again. It also rewrites the file
                              in Lidra's one layout, so read it again before you edit it
    lidra test file.lid     the same, and every rule must have a test: finish with this
    lidra run file.lid words
    lidra guide while         any word of the language or name of a function
    lidra guide List          what a type can do: Text, Int, Decimal, Map, Set, Option, Date,
                              Json, system.Files, ...
    lidra guide system        files, network, settings ..., and exit codes
    lidra guide word_count    a whole example. Also todo (saves), links (work at once),
                              sums (types inside themselves), calculator (typed commands)
    lidra guide screens       programs with buttons and pages
    lidra guide tests         long tests and mocks
...
```

The rest of the page is a program of about 70 lines that reads a file and reports late fees, an app that keeps count of pocket money, the rules of the language in 16 short points, and a table that turns six habits into Lidra (`class`, `throw`, `null`, the `? :` operator, regular expressions, `async`).

:::note
The guide says that `lidra test` does "the same" as `lidra check`. Both check the file and run its tests, but only `lidra check` rewrites the file in Lidra's layout. See [lidra check](../tool/check.md).
:::

## Topics of `lidra guide`

`lidra guide` takes one word. It looks for it in this order: a page, an example, a name of the standard library, a word of the language.

| You ask for | You get |
|---|---|
| Nothing | The guide |
| `screens`, `tests`, `libraries`, `packages`, `typings` | That page of the kit |
| An example: `hello`, `calculator`, `word_count`, `numbered`, `sums`, `todo`, `links`, `calculator_screen`, `todo_screen`, `journal`, `headlines`, `pinboard`, `rainfall`, `catch`, `stations`, `invoices`, `reading_list` | The whole program, as it stands in the repository's `examples` folder, where it is tested |
| A type, such as `Set`, `Text`, `system.Files` or `Date` | Its declaration, how one is made or mocked, and each function on it once, with inputs, defaults, result and errors |
| An element, an error or a function of the library, such as `Button`, `NoSuchFile` or `most` | Its declaration |
| A function on a type, alone or after its type and a dot, such as `contains` or `List.map_together` | Each function of that name, with its type |
| A word of the language, such as `keeps`, `match` or `shared` | The form it takes, in one or two lines |
| The name of a record type in a `.lid` file of the current folder | That type, the functions that work on whatever includes it, and the types that include it |
| `js name`, `lidra name`, and the other languages | What a library or a package offers. See [Using libraries from other languages](../interop/overview.md) and [Packages written in Lidra](../packages/lidra-packages.md) |

### A type

The reference is read out of the library's own declarations, so it cannot be out of date. Only what a program can use is shown, and nothing about how it works inside.

```console
$ lidra guide Set
export type Set<T: Equal>
  .count -> Int
  .is_empty() -> Bool
  .contains(item: T) -> Bool
  .add(item: T) -> Set<T>
  .remove(item: T) -> Set<T>
  .both(other: Set<T>) -> Set<T>
  .either(other: Set<T>) -> Set<T>
  .without(other: Set<T>) -> Set<T>
Set(["a", "b"]) makes one
```

The last line is the note from `kit/notes.txt`: a declaration does not say how a value is made, so the note does.

### A function or an error

```console
$ lidra guide contains
DateRange.contains(date: Date) -> Bool
Text.contains(part: Text) -> Bool
List<T>.contains(item: T) -> Bool
Map<K, V>.contains(key: K) -> Bool
Set<T>.contains(item: T) -> Bool
$ lidra guide List.map_together
List<T>.map_together<R, E>(do: fn(T) -> R fails E, limit: Int = 9223372036854775807) -> List<R> fails E
Results stand in the order of the list. In a test, a mock clock counts tasks side by side as one wait.
$ lidra guide NoSuchFile
export error NoSuchFile(name: Text) "There is no file called {name}."
```

### A word of the language

```console
$ lidra guide keeps
fn sell(seat: Int) -> Sale keeps never_twice { ... }    links code to the rules and choices at the top of the file
$ lidra guide asking
test asking [add("Tea"), drop("Tea")] shows ["1 open: Tea", "There is no tool called drop, only add."]
Runs main as an agent does, with "mcp" as the program's words. An action answers with what show gives.
```

### A type of your own program

When the word starts with a capital letter, the tool also reads the `.lid` files of the folder it is run in. For a record type it prints the type, each function that takes whatever includes it, and the types that include it. In a folder that holds the example `invoices.lid`:

```console
$ lidra guide Dated
type Dated {
  made: Date
  touched: Option<Date>
  rule in_order "Nothing is touched before it is made." {
    (touched else made) >= made
  }
}

fn age<T: Dated>(paper: T, today: Date) -> Int
fn touch<T: Dated>(paper: T, today: Date) -> T fails T

Included by Invoice, Letter
```

### A word that Lidra does not have

The tool names the closest word if it differs by one or two characters, lists everything that can be asked for, writes both to standard error, and exits with status 2. A name that only the library itself uses counts as a word that Lidra does not have.

```console
$ lidra guide Buton
Lidra has nothing called Buton.
  try: lidra guide Button
Pages: system screens tests libraries typings
Types: Decimal Int Float Text Option List Map Set Bytes Terminal Files Reader Writer Editor ...
Elements: Words Readout Prose Button Picker Shortcut Toggle Field Tabs Choice DayField Row ...
Errors: DivideByZero NotANumber TooBig NoSuchItem NotText NotBytes NotADate NotATime ...
Functions: saved least rising falling most standard_theme
Examples: hello calculator word_count numbered sums todo links calculator_screen todo_screen ...
```

The lines are cut short here. The real answer lists every type, element, error, function and example.

## The agent file

`kit/lidra-author.md` is the one file of the kit that is written for a harness. It is a subagent definition with front matter (`name: lidra-author`, a description, and the tools `Read, Write, Edit, Glob, Grep, Bash`), followed by seven steps:

1. Run `lidra guide`, and `lidra guide screens` if the program has a screen.
2. Read the goals, rules and choices of the code you will change. If the request goes against one, stop and say so. Only the owner can change them.
3. Write the smallest change. Give a new rule to anything that must never break, and a `choice` to a decision that somebody could later take for a mistake.
4. Give every rule a test, and test what the request asks for.
5. Run `lidra check` and fix all that it reports. When a name is not there, look it up with `lidra guide` and the type's name. Do not guess twice.
6. Run `lidra cover` with the file and `--break`. For each line that breaks without a test noticing, and that your change touched, add a test that would.
7. Finish with `lidra test`, then run the program once as its user would.

It ends with one prohibition and one duty: never delete or weaken a goal, rule, choice or test to get past a problem, and end with what changed, which goal it serves, and the last line of `lidra test`.

:::why
The steps put reading the intent before writing, and they make the agent stop when a request goes against a rule. In the project's trial, agents that broke a rule had all warned the owner about it and did it all the same, so the agent file asks for a stop, not a warning.
:::

## Giving the kit to an agent

The agent needs two things: the `lidra` tool on its path, and one instruction that sends it to `lidra guide` before it writes. How you give that instruction depends on the harness.

| Way | What you do |
|---|---|
| A subagent | Copy `kit/lidra-author.md` from the repository into the folder where your harness keeps subagent files. Its front matter is in the form that Claude Code reads, where the folder is `.claude/agents` in your project |
| A skill, or a rules file of the project | Write the instruction once, where the harness loads it for work on `.lid` files. The seven steps above are the whole text you need |
| A system prompt, or a plain request | Ask the agent to run `lidra guide` and then to write what you want |
| MCP | Add the [lidra MCP server](mcp.md). Its first words to the agent are the opening of the guide and the order in which to call its tools, so it needs no other instruction |

The shortest instruction that works is one sentence:

```text
This project is written in Lidra. Run `lidra guide` before you write or change any .lid file,
and follow kit/lidra-author.md.
```

An agent that cannot run commands cannot use the kit as designed, because the checker's messages are half of the teaching. Give such an agent the page [A one-page guide for agents](writing-lidra.md) as text, and run `lidra check` for it.

## How well the kit works

The kit is measured by two trials in the repository, under `docs/trials`.

| Trial | Result |
|---|---|
| Ten small tasks, one agent new to Lidra for each, with only the tool and the agent file. A task is passed when `lidra test` accepts the program and a check that the agent never sees does too | All 10 passed, in two runs. The goal was 8 |
| Ten programs with a rule whose reason comes from outside the code, each given to one agent with its rules and to another without them, with a request that tempts the agent to break the rule | With the rules in the code, none of 10 was broken. Without them, 4 of 10 were |

Both trials used one model (Claude Sonnet), one try for each task, and small programs. They show that the approach works, and not how it holds for other models or for large programs.

## See also

- [The lidra MCP server](mcp.md): the same teaching, offered as tools
- [A one-page guide for agents](writing-lidra.md): the rules and first mistakes on one page
- [lidra intent](../tool/intent.md): what an agent reads before it changes a program
- [Coverage and broken lines](../testing/coverage.md): what `lidra cover --break` does in step 6
- [Typings files](../interop/typings.md): what `lidra guide typings` helps to settle
- [Intent: goals, rules and choices](../guide/intent.md)
