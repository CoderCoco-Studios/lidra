---
title: The lidra command
summary: The synopsis of the lidra tool, a table of every command, what all commands share, and the exit statuses.
---

One program, `lidra`, checks Lidra code, runs its tests, runs and builds the program, manages its packages and teaches the language. There is no separate compiler, test runner, formatter or package manager to install or to keep in step.

This page lists every command and says what they have in common. Each command has a page of its own in this section.

## Synopsis

```console
$ lidra <command> [<file>.lid] [<options and words>]
```

Most commands take one Lidra file: the file that holds the program's `main`, or any other file of the program. The commands for packages, for the guide and for the tool itself take no file and work on the folder they are started in.

`lidra` with no command, with an unknown command, or with an option that the command does not have prints the list of commands on standard error and ends with exit status 2. `lidra --help` and `lidra help` are not commands of their own: they print the list for that same reason.

## Commands

### Work on a program

| Command | What it does | Page |
| --- | --- | --- |
| `lidra check file.lid` | Checks the file, puts it in Lidra's layout, and runs the tests a change could affect | [lidra check](check.md) |
| `lidra test file.lid` | The same without the layout, and fails if a rule has no test | [lidra test](test.md) |
| `lidra cover file.lid` | Runs the tests, then lists the code they never run | [lidra cover](cover.md) |
| `lidra run file.lid` | Checks the file, then runs the program | [lidra run](run.md) |
| `lidra build file.lid` | Checks the file, then writes a program beside it | [lidra build](build.md) |
| `lidra debug file.lid` | Runs the program in GDB or LLDB | [lidra debug](debug.md) |
| `lidra debug --editor` | The same, for an editor that starts it | [Debugging in an editor](debug-editor.md) |
| `lidra export file.lid js` | Writes a package for another language to call | [lidra export](export.md) |
| `lidra draw file.lid` | Prints the app's first screen in rows of characters | [lidra draw](draw.md) |
| `lidra intent file.lid` | Shows the goals, rules and choices, and the code and tests behind them | [lidra intent](intent.md) |
| `lidra speed file.lid` | Times each `speed` block | [lidra speed and lidra record](speed-record.md) |
| `lidra record file.lid name` | Records what a real service answers, for tests to use | [lidra speed and lidra record](speed-record.md) |

### Manage packages

| Command | What it does | Page |
| --- | --- | --- |
| `lidra add js name` | Adds a package to the project file | [lidra add, remove, update and find](packages.md) |
| `lidra remove js name` | Takes a package out | [lidra add, remove, update and find](packages.md) |
| `lidra update` | Lists newer versions, or takes the newest of one package | [lidra add, remove, update and find](packages.md) |
| `lidra find words` | Lists packages written in Lidra on GitHub | [lidra add, remove, update and find](packages.md) |
| `lidra publish` | Checks the package of this folder and shows what a new version changes | [Other commands](other-commands.md#lidra-publish) |
| `lidra typings` | Lists what the typings of libraries are not sure about | [Other commands](other-commands.md#lidra-typings) |

### Learn and connect

| Command | What it does | Page |
| --- | --- | --- |
| `lidra guide` | Teaches Lidra in one page, or shows one word, library or example | [Other commands](other-commands.md#lidra-guide) |
| `lidra mcp` | Offers the tool to an AI app over the Model Context Protocol | [Other commands](other-commands.md#lidra-mcp) |
| `lidra version` | Prints the version of Lidra | [Other commands](other-commands.md#lidra-version) |
| `lidra upgrade` | Puts the newest release in this one's place | [Other commands](other-commands.md#lidra-upgrade) |

## What all commands share

### The file

A command that takes a file takes exactly one. Its name ends in `.lid`, and it is UTF-8 text. The tool reads that file, every file it imports, the tests file beside each of them (`bill.tests.lid` beside `bill.lid`), the typings files of the libraries it imports, and the project file of its folder, if there is one. You never list the files of a program: the imports say what belongs to it.

A tests file is not given to a command by itself:

```console
$ lidra test bill.tests.lid
bill.tests.lid holds the tests of bill.lid, which are run with it: lidra test bill.lid
```

### Checking first

Every command that takes a file checks the whole program before it does anything else. If the checker finds a problem, the command prints it and stops with exit status 1: nothing runs, and nothing is built.

Most commands then run the program's tests, and stop in the same way when one fails. A program with a failing test is not run, built, exported or covered.

| Command | Checks | Runs tests | Stops on a failing test | A rule without a test |
| --- | --- | --- | --- | --- |
| `check` | Yes | Those a change could affect | Yes | Listed under `Not proved yet` |
| `test` | Yes | Those a change could affect | Yes | A problem: exit status 1 |
| `cover`, `intent` | Yes | Those a change could affect | Yes | Listed in the report |
| `run`, `build`, `debug`, `export` | Yes | Those a change could affect | Yes | A warning on standard error, every time |
| `draw` | Yes | No | No | Not mentioned |
| `speed` | Yes | No, only the `speed` blocks | No | Not mentioned |
| `record` | Yes | Only the tests that use the recording | Yes | Not mentioned |

"Those a change could affect" is explained on [Testing overview](../testing/overview.md#which-tests-a-command-runs): the tool remembers each test that passed under a fingerprint of the test and of every function it reaches, and does not run it again until one of those changes. `--all` on `check` and `test` runs every test.

:::why
An agent that only ever calls `lidra run` must not be able to run code that breaks a rule and miss it. So the tests are part of every command that produces something, and their cost follows the size of the change, not of the program.
:::

### Standard output and standard error

Problems, warnings and progress lines such as `Fetching slugify 1.6.9` go to standard error. What a command was asked for goes to standard output: the `OK` summary, a report, the screen that `draw` prints, and the output of a program under `run`. A script can therefore read a program's output without the tool's messages in it.

The shape of a problem is described on [Messages from the checker](messages.md).

### The `.lidra` folder

The tool keeps what it remembers in a folder named `.lidra` beside the program: which tests passed, the last times of each `speed`, and notes on what tests saw libraries do. The folder only saves time. It is safe to delete, and it does not belong in version control. [Environment variables and files](environment.md) lists what is in it.

Apart from `.lidra`, a command leaves nothing behind except what it was asked to write: a built program, a report, a recording.

### Only `check` rewrites your files

`lidra check` puts each file of the program in Lidra's one layout and says so. No other command changes a source file. `lidra test`, `lidra run` and `lidra build` read a file as it is, in any layout.

| Command | Writes in the program's folder |
| --- | --- |
| `check` | The program's files, in Lidra's layout. The project file, in the same way. New typings files for libraries |
| `test` | Nothing, unless asked: `--save` writes a saved result, `--junit` a report |
| `cover` | Nothing, unless asked: `--page` and `--lcov` write a report |
| `build` | The program, a page folder, a `.wasm` file or an Android app |
| `export` | A folder with the package |
| `record` | `recordings/<name>.json` |
| `add`, `remove`, `update` | The project file and `packages.lock` |
| `publish --withdraw` | The project file |
| All of the above, and `run`, `intent`, `speed` | The `.lidra` folder |

### Options

Options start with `--` and stand after the file's name. An option that takes a value takes it as the next word: `--tries 20000`, never `--tries=20000`. There are no short options and no global options.

`lidra run` and `lidra debug` hand every word after the file's name to the program, apart from `--on` and its place straight after the name. See [lidra run](run.md#arguments).

## Exit status

| Status | Meaning |
| --- | --- |
| 0 | The command did what it was asked. For `check`, `test`, `cover` and `intent`: the program has no problem and every test that ran passed |
| 1 | The program has a problem, a test fails, a rule has no test (`lidra test`), or tests run less of the code than `--lines` or `--branches` asks for. The problems are on standard error |
| 2 | The tool could not do its work: the command or an option is unknown, the file is missing or is not a `.lid` file, a tool that the work needs is not installed, a package cannot be fetched, or something is wrong in Lidra itself |

Three commands pass on a status that is not their own:

- `lidra run` ends with the exit status of the program it ran. A program ends with 0 when `main` reaches its end, with the code it gives to `system.exit`, and with 101 when it meets a bug. A program that a signal stopped counts as 1.
- `lidra debug` ends with the exit status of the debugger.
- `lidra update js name` and `lidra update lidra name` run `lidra test` on the program after a change, and end with its status.

`lidra test file.lid --watch`, `lidra run file.lid --on web` and `lidra mcp` run until they are stopped.

## Examples

Check a program, then run it:

```console
$ lidra check bill.lid
OK: 1 module, 3 functions, 2 tests (2 run)
Not proved yet:
  rule no_one_free: Nobody pays nothing while another pays more than a cent.
native: yes. page: no, it has no Screen. wasm: yes.
$ lidra run bill.lid
bill.lid:3:8: warning: rule no_one_free has no test
    rule no_one_free "Nobody pays nothing while another pays more than a cent."
         ^
  module Bill: Split a restaurant bill fairly.
334, 333, 333
```

A file that is not there, and a name that is not a Lidra file's, are refused with exit status 2:

```console
$ lidra check nothere.lid
There is no file called nothere.lid.
$ lidra check bill.txt
A Lidra file's name ends in .lid, and bill.txt does not.
```

## See also

- [lidra check](check.md)
- [lidra test](test.md)
- [Messages from the checker](messages.md)
- [Environment variables and files](environment.md)
- [Testing overview](../testing/overview.md)
- [The lidra MCP server](../agents/mcp.md)
