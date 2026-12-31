---
title: Other commands
summary: Reference for lidra guide, typings, publish, mcp, version and upgrade, the commands that take no program file.
---

The commands on this page do not check, run or build a program. They teach the language, settle and share packages, connect the tool to an AI app, and look after the tool itself. None of them takes a Lidra file, and all of them work on the folder they are started in.

| Command | What it does |
| --- | --- |
| [`lidra guide`](#lidra-guide) | Teaches Lidra in one page, or shows one word, library, package or example |
| [`lidra typings`](#lidra-typings) | Lists what the typings of libraries are not sure about |
| [`lidra publish`](#lidra-publish) | Checks the package of this folder, and with `--now` publishes it |
| [`lidra mcp`](#lidra-mcp) | Offers the tool to an AI app that speaks MCP |
| [`lidra version`](#lidra-version) | Prints the version of Lidra |
| [`lidra upgrade`](#lidra-upgrade) | Puts the newest release in this one's place |

## lidra guide

### Synopsis

```console
$ lidra guide
$ lidra guide <word>
$ lidra guide <language> <library> [<function>]
$ lidra guide lidra <owner>/<repository> [<name>]
```

### Description

No AI model has been trained on Lidra, so the tool carries its own teaching. `lidra guide` prints it on standard output. Everything it prints is inside the tool, in the version you have: it needs no network, and it cannot describe another version than the one that will check your code.

| Form | Prints |
| --- | --- |
| `lidra guide` | The language in one page: two whole programs, the rules of the language and the mistakes to avoid |
| `lidra guide screens` | A second page, for programs with a screen |
| `lidra guide tests` | A page on long tests, mocks and coverage |
| `lidra guide libraries` | A page on using libraries from other languages |
| `lidra guide packages` | A page on using and making packages written in Lidra |
| `lidra guide typings` | The steps for settling what a library's typings are not sure about |
| `lidra guide List` | A type of the standard library: its declaration and every function on it |
| `lidra guide List.map` | One function, with its whole signature |
| `lidra guide Button` | An element, with its parameters and their defaults |
| `lidra guide NoSuchFile` | An error, with its message |
| `lidra guide while` | A word of the language, with a line or two of example |
| `lidra guide word_count` | A whole example program. `lidra guide` with a word it does not know lists the examples |
| `lidra guide js slugify` | What a library of another language offers, as Lidra sees it. The library must be in the project file, or come with the language |
| `lidra guide js slugify slugify` | One function of that library |
| `lidra guide lidra ann/colors` | What a package written in Lidra offers, with its goals and rules |
| `lidra guide lidra ann/colors shade` | One name of that package |

A word that the guide does not know is answered with the closest known word, when one is close, and with the list of everything it does know: pages, types, elements, errors, functions and examples.

[The agent kit](../agents/kit.md) describes how an agent uses these pages.

### Exit status

| Status | Meaning |
| --- | --- |
| 0 | The page or the word was printed |
| 2 | Nothing has that name, the library is not in the project file, or too many words were given |

### Examples

```console
$ lidra guide Option
export type Option<T> = None | Some(value: T)
Some(value) or None
found else "nothing"    if found is Some(name) { ... }    match found { Some(name) => ...  None => ... }
$ lidra guide List.map
List<T>.map<R, E>(do: fn(T) -> R fails E) -> List<R> fails E
$ lidra guide while
while left > 0 { left -= 1 }    while true { if done { break } }
$ lidra guide NoSuchFile
export error NoSuchFile(name: Text) "There is no file called {name}."
$ lidra guide Button
export view Button(label: Text, press: Action, tone: Tone = Plain, copies: Option<Text> = None, look: List<Trait> = [])
```

A whole example:

```console
$ lidra guide hello
goal Hello "Greet someone. The smallest useful program."

module Hello for Hello

fn greeting(name: Text) -> Text { "Hello, {name}!" }
test greeting("world") == "Hello, world!"

fn main(terminal: Terminal) { terminal.print(greeting("world")) }
```

A library:

```console
$ lidra guide js slugify slugify
fn slugify(
  string: Text,
  options {
    replacement: Text,
    lower: Bool,
    strict: Bool,
    locale: Text,
    trim: Bool
  }
) -> Text
```

A word it does not know. The long lists are cut short here with `...`:

```console
$ lidra guide Lisst
Lidra has nothing called Lisst.
  try: lidra guide List
Pages: screens tests libraries typings
Types: Decimal Int Float Text Option List Map Set Bytes Terminal Files ...
Elements: Words Readout Prose Button Picker Shortcut Toggle Field Tabs ...
Errors: DivideByZero NotANumber TooBig NoSuchItem NotText NotBytes ...
Functions: saved least rising falling most standard_theme
Examples: hello calculator word_count numbered sums todo links calculator_screen todo_screen journal headlines pinboard rainfall catch stations invoices reading_list
```

## lidra typings

### Synopsis

```console
$ lidra typings
$ lidra typings <language> <library>
```

### Description

A typings file says, in Lidra's types, what a library of another language takes and gives. `lidra check` writes one for each library a program imports, in the folder `typings` beside the program. Where the library itself does not say what a function gives, Lidra has to guess, and marks the line. See [Typings files](../interop/typings.md).

`lidra typings` lists, for every typings file of the folder, the lines that are not sure: those that Lidra guessed, and those that give `Any`.

`lidra typings <language> <library>` goes further for one library. For each unsure line it gathers what may settle it: what the program's tests saw the function give back, and the places in the library's own code and documentation that are worth reading. `lidra guide typings` gives the steps to follow with that.

The command changes nothing. It reads the typings files, the notes of earlier test runs in `.lidra/saw`, and the library's files in the cache folder.

### Exit status

| Status | Meaning |
| --- | --- |
| 0 | The list was printed, whether or not anything is unsure |
| 2 | There is no typings file for that library, or the words do not fit |

### Examples

```console
$ lidra typings
Every line in typings is sure.
$ lidra typings js slugify
Every line in typings/slugify.js.types.lid is sure.
$ lidra typings js nothing
There is no typings/nothing.js.types.lid. lidra check writes it when a program uses nothing.
```

## lidra publish

### Synopsis

```console
$ lidra publish
$ lidra publish --now
$ lidra publish --withdraw <version> "<why>"
```

### Description

A package written in Lidra is a folder in a Git repository on GitHub, and a version of it is a tag in that repository. `lidra publish` is the command that makes the tag, after checking everything that could embarrass you later. [Publishing a package](../packages/publishing.md) teaches the whole task. This section is the reference for the command.

**`lidra publish` sends nothing.** It checks the package of the folder it runs in, and prints what a new version would be: what it changes for those who use it, the files it would hold, and the command that publishes it. It reads the repository online, to see which versions exist, and writes nowhere.

It refuses, with exit status 2 and the list of what is wrong, when:

- the project file has no `publishes "owner/repository" 0.1.0` line, no `license` line under it, or no `needs lidra` line;
- the folder is in no Git repository, nothing is committed, or the repository has no remote that is `github.com/owner/repository`;
- files of the package are not committed, or the commit is not pushed;
- the version is published already, or is lower than the first one;
- a package it uses comes from a folder on this machine, which others do not have;
- a file looks as if it holds a secret: a `.env` file, a key store, a private key, or what looks like a key for a well-known service;
- the `.lidra` folder is committed;
- a file's name cannot exist on Windows, or two names differ only in a way that macOS and Windows do not tell apart;
- the tests do not pass. They are run with `lidra test --all` on a copy of exactly what Git holds at that commit, not on your working folder;
- the version number is too low for what changed since the last version. The command compares what the two versions offer, names the lowest honest number, and lists the changes that decide it.

**`lidra publish --now` publishes.** It runs the same checks, and then pushes the tag for that version to the repository. A published version never changes and cannot be taken back: others may keep copies, as its license allows. After the first version, the command reminds you to give the repository the topic `lidra-package`, so that [`lidra find`](packages.md#lidra-find) lists it.

**`lidra publish --withdraw <version> "<why>"`** writes in the project file that nobody should take that version any more, with the reason. It publishes nothing by itself: others learn of it from the next version, so give the package a higher version, commit, push and publish. [`lidra update`](packages.md#lidra-update) then tells those who use the withdrawn version, with your reason. The reason is one line, without quotes inside it.

:::warning
`lidra publish --now` cannot be undone. An agent runs it only after the owner has read what `lidra publish` printed and has said yes to that version, and never chooses the license.
:::

### Options

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--now` | None | Off | Publishes the version, after the same checks |
| `--withdraw` | A version, then a reason in quotes | None | Writes in the project file that the version is withdrawn |

### Files it reads and writes

| File | Read | Written |
| --- | --- | --- |
| The project file | Yes | Only by `--withdraw` |
| The Git repository of the folder, and its remote | Yes | `--now` pushes one tag. Nothing else is pushed |
| A folder `lidra-published-<number>` in the system's temporary folder | Yes | The copy that is tested. Removed afterwards |

It needs `git`.

### Exit status

| Status | Meaning |
| --- | --- |
| 0 | The package is ready, was published, or the withdrawal was written |
| 2 | The package cannot be published. Each reason is listed, most with a `try:` line |

## lidra mcp

### Synopsis

```console
$ lidra mcp
```

### Description

`lidra mcp` makes the tool a server of the Model Context Protocol, the common way for AI apps to call outside tools. An AI app starts the command in the folder of a project and talks to it over standard input and output. You do not run it by hand.

The server offers five tools:

| Tool | Gives the agent |
| --- | --- |
| `guide` | The page that teaches Lidra, or one word of it, as `lidra guide` does |
| `intent` | The goals, rules and choices of a file, as [`lidra intent`](intent.md) does |
| `check` | `OK` and the summary, or each problem with its place and how to fix it |
| `test` | The same as `lidra test` |
| `run` | What the program printed, and how it ended. The program is stopped after 30 seconds, unless the call asks for another limit |

The server works only on files in the folder it was started in. A program that `run` starts can still do whatever its `main` asks for, so let the AI app ask you before it calls `run`.

In Claude Code, for example, the server is added to a project with `claude mcp add lidra -- lidra mcp`.

[The lidra MCP server](../agents/mcp.md) describes each tool, its inputs and its answers. To give an agent tools in a program of your own, see [Tools in your own app](../agents/app-tools.md).

### Exit status

| Status | Meaning |
| --- | --- |
| 0 | The AI app closed the connection |
| 2 | Something follows `mcp` on the command line |

## lidra version

### Synopsis

```console
$ lidra version
$ lidra --version
```

### Description

Prints the name of the tool and its version on one line, and ends with exit status 0. The version is that of the language, the standard library and the guide at once, since all three are inside the tool.

### Examples

```console
$ lidra version
lidra 0.2.0
```

## lidra upgrade

### Synopsis

```console
$ lidra upgrade
```

### Description

`lidra upgrade` replaces the tool that is running with the newest release. It:

1. Fetches the list of the newest release from Lidra's releases on GitHub, with `curl`. Where a machine has `wget` and no `curl`, it uses `wget`, if that is GNU's or Alpine's. The `wget` that BusyBox itself brings checks no certificate, and the command says to install `curl`.
2. Stops if this version is the newest already, and says so.
3. Fetches the download for this system, and compares its SHA-256 fingerprint with the one in the list.
4. Unpacks it beside the running tool, and starts the new tool once to see that it runs on this machine and says the version that was expected.
5. Puts the new tool in the old one's place.

If any step fails, the version you have stays, and the command says why. On Windows the old program is kept beside the new one as `lidra.old.exe` until the next upgrade, because Windows does not let a running program be deleted.

There are downloads for Linux on x64 and on ARM64, and for Windows on x64. Release 0.1.0 has none for ARM64 yet. On another system the command says to build Lidra from its source. See [Install Lidra](../start/install.md).

Your programs are not touched. After an upgrade, every test runs once more, because the version of Lidra is part of what a remembered test is remembered under.

### Files it reads and writes

| File | Read | Written |
| --- | --- | --- |
| The `lidra` program itself | Yes | Replaced by the new version |
| A folder `.lidra-upgrade-<number>` beside it | Yes | The download. Removed afterwards |

It needs `curl` or `wget`, and `tar`, and it must be allowed to write in the folder that holds `lidra`.

### Exit status

| Status | Meaning |
| --- | --- |
| 0 | The tool was upgraded, or was the newest version already |
| 2 | The upgrade could not be done, and the version you have stays |

### Environment

| Variable | Effect |
| --- | --- |
| `LIDRA_FROM` | Another address that holds the same files as Lidra's releases page, for a mirror. It must be an `https` address |

## See also

- [The lidra command](overview.md)
- [lidra add, remove, update and find](packages.md)
- [The agent kit](../agents/kit.md)
- [The lidra MCP server](../agents/mcp.md)
- [Publishing a package](../packages/publishing.md)
- [Typings files](../interop/typings.md)
