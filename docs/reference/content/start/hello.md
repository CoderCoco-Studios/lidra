---
title: Your first program
summary: Write a first Lidra program, then check, test, run and build it, with every command's output and an explanation of each line.
---

This page takes one small program through the whole cycle: write it, check it, test it, run it and build it. Then it grows the program by one rule, so that you see how intent, code and tests hold each other. You need the `lidra` tool, as [Install Lidra](install.md) describes, and a text editor.

## Write it

Make a folder, and save this in it as `hello.lid`:

```lidra
module Hello "Greet someone. The smallest useful program."

fn greeting(name: Text) -> Text { "Hello, {name}!" }
test greeting("world") == "Hello, world!"

fn main(terminal: system.Terminal) { terminal.print(greeting("world")) }
```

Run it:

```console
$ lidra run hello.lid
Hello, world!
```

## Each line

**`module Hello "Greet someone. The smallest useful program."`** Every file starts with a line that names its contents and says in a sentence what they are for. The sentence is the goal of the file, and the checker refuses a file without one. The sentence is not decoration. It is printed under every message about this file, so whoever reads a problem also reads what the code is for.

A file's name follows from its module: `Hello` lives in `hello.lid`, and `LateFees` would live in `late_fees.lid`.

**`fn greeting(name: Text) -> Text { "Hello, {name}!" }`** declares a function. It takes one `Text` called `name` and gives back a `Text`. The last expression of a function is its result, so there is no `return` here. Braces inside a text hold an expression whose value is put in its place.

**`test greeting("world") == "Hello, world!"`** is a test. It stands on the line under the function it tests and needs no name, no import and no test framework. It passes when the condition is true.

**`fn main(terminal: system.Terminal) { ... }`** is where the program starts. `main` asks for a `system.Terminal` in its parameters. That is an access: the only way this program can print or read lines. `system` is Lidra's own name for what lies outside the program, and `lidra guide system` lists what is in it. A program whose `main` asks only for a `system.Terminal` cannot touch files or the network, and anyone can see that from this one line. The system that starts the program hands `main` each access it asks for; no other function is given one from outside. There are nine kinds of access: `system.Terminal`, `system.Screen`, `system.Files`, `system.Network`, `system.Clock`, `system.Random`, `system.Settings`, `system.Programs` and `system.Agents`. [Access](../guide/access.md#the-kinds-of-access) says what each is for.

**`terminal.print(greeting("world"))`** prints one line.

There are no semicolons and no comments. What a comment would say belongs in the goal, or in the rules and choices that come later on this page.

## Check it

`lidra check` reads the file, checks names, types, access and intent, and runs the tests:

```console
$ lidra check hello.lid
OK: 1 module, 2 functions, 1 test (1 run)
native: yes. page: no, it has no Screen. wasm: yes.
```

The first line counts what the file holds and says how many tests ran. The second says where this program can run: as a native program, and as a WebAssembly file, but not as a web page, because it shows no screen.

When something is wrong, the message gives the file, line and column, the line itself, and the goal the code serves. Passing a number where a text belongs:

```console
$ lidra check hello.lid
hello.lid:6:62: greeting needs a Text for name, but got an Int
  fn main(terminal: system.Terminal) { terminal.print(greeting(42)) }
                                                               ^
  module Hello: Greet someone. The smallest useful program.
```

Leaving out the module line:

```console
$ lidra check nogoal.lid
nogoal.lid:1:1: a file starts with its module or app line
  fn main(terminal: system.Terminal) { terminal.print("Hello, world!") }
  ^
  try: module Shop "What this file is for."
```

Reaching for something the function was not given. There is no global `print`:

```console
$ lidra check noprint.lid
noprint.lid:4:3: there is no function called print
    print("making a greeting")
    ^
  module Noprint: Greet someone. The smallest useful program.
```

Saving the module `Hello` under another name:

```console
$ lidra check greet.lid
greet.lid:1:8: this file holds Hello, so its name should be hello.lid
  module Hello "Greet someone. The smallest useful program."
         ^
  module Hello: Greet someone. The smallest useful program.
```

### One layout

`lidra check` also rewrites the file into Lidra's one layout. Suppose the file was typed like this:

```text
module Hello "Greet someone. The smallest useful program."
fn greeting(name:Text)->Text {
    "Hello, {name}!"
}
test greeting("world")=="Hello, world!"
fn main(terminal:Terminal){terminal.print(greeting("world"))}
```

```console
$ lidra check hello.lid
Put hello.lid in Lidra's layout: 5 lines changed.
OK: 1 module, 2 functions, 1 test (1 run)
native: yes. page: no, it has no Screen. wasm: yes.
```

The file on disk has changed. Spacing, indentation and the blank line after the module line are fixed, and the short function is on one line:

```lidra
module Hello "Greet someone. The smallest useful program."

fn greeting(name: Text) -> Text { "Hello, {name}!" }
test greeting("world") == "Hello, world!"
fn main(terminal: system.Terminal) { terminal.print(greeting("world")) }
```

Because `check` changes the file, read it again before you edit it further. Only `check` does this: `test`, `run` and `build` leave the file as it is. [Layout and naming conventions](../guide/style.md) describes the layout.

## Test it

`lidra check` already ran the test. Lidra remembers which tests passed, and runs a test again only when a change could affect it. So `lidra test` straight after a check reports the test as unchanged:

```console
$ lidra test hello.lid
OK: 1 module, 2 functions, 1 test (unchanged)
```

`--all` runs every test regardless:

```console
$ lidra test hello.lid --all
OK: 1 module, 2 functions, 1 test (1 run)
```

A failing test shows the expression, what it gave and what was expected. With the test changed to expect a capital `W`:

```console
$ lidra check hello.lid
hello.lid:4:1: test failed
  test greeting("world") == "Hello, World!"
  ^
  greeting("world") gave "Hello, world!"
  expected "Hello, World!"
  module Hello: Greet someone. The smallest useful program.
```

`lidra run` prints the same and does not start the program. A program whose tests fail does not run.

`check` and `test` differ in one thing: `lidra test` also fails when a rule has no test. The next section shows that.

## Give it a rule

The program greets the world. Make it greet the people named on the command line, and state what happens when nobody is named. That last part is a decision somebody could undo by accident, so it becomes a rule.

```lidra
module Hello "Greet someone. The smallest useful program."
  rule somebody "With no name given, it greets the world."

fn greeting(name: Text) -> Text { "Hello, {name}!" }
test greeting("world") == "Hello, world!"

fn greetings(names: List<Text>) -> List<Text>
  keeps somebody
{
  if names.is_empty() { return [greeting("world")] }
  names.map(greeting)
}
test greetings(["Ann", "Bo"]) == ["Hello, Ann!", "Hello, Bo!"]

fn main(terminal: system.Terminal, settings: system.Settings) {
  for line in greetings(settings.words) { terminal.print(line) }
}
```

What is new:

- **`rule somebody "..."`** stands under the module line, indented. A rule has a name and a sentence, and states something that must always hold.
- **`keeps somebody`** on `greetings` links the function to the rule. Whoever opens this function sees which rule it upholds, and the checker prints the rule under every problem in it.
- **`return`** leaves a function early. The last line, `names.map(greeting)`, is the result otherwise. `map` calls `greeting` for each name and gives the list of results.
- **`settings: system.Settings`** is a second access. `settings.words` holds the words that follow the program's name on the command line.
- **`for line in ...`** goes through a list.

Check it:

```console
$ lidra check hello.lid
OK: 1 module, 3 functions, 2 tests (2 run)
Not proved yet:
  rule somebody: With no name given, it greets the world.
native: yes. page: no, it has no Screen. wasm: yes.
```

The check passes and says what is missing: no test proves the rule. `lidra test` is stricter, and fails:

```console
$ lidra test hello.lid
hello.lid:2:8: rule somebody has no test
    rule somebody "With no name given, it greets the world."
         ^
  module Hello: Greet someone. The smallest useful program.
```

`lidra run` still starts the program, with the same text as a warning. A rule without a test never goes quiet.

Add the proof under the function. A test that starts with a rule's name and a colon proves that rule:

```lidra
test greetings(["Ann", "Bo"]) == ["Hello, Ann!", "Hello, Bo!"]
test somebody: greetings([]) == ["Hello, world!"]
```

```console
$ lidra test hello.lid
OK: 1 module, 3 functions, 3 tests (1 run, 2 unchanged)
```

Words after the file's name pick tests. `lidra test hello.lid somebody` runs only the tests of that rule:

```console
$ lidra test hello.lid somebody
OK: 1 module, 3 functions, 3 tests (1 run, 2 left out)
```

:::why
`check` is for the middle of the work, when a rule may be written before its proof. `test` is the command to finish with: it holds every rule to a test, so a rule cannot be claimed and never proved.
:::

## Run it

`lidra run` checks the file, runs the tests a change could affect, compiles the program and starts it. Words after the file's name go to the program:

```console
$ lidra run hello.lid
Hello, world!
```

```console
$ lidra run hello.lid Ann Bo
Hello, Ann!
Hello, Bo!
```

```console
$ lidra run hello.lid "Grace Hopper"
Hello, Grace Hopper!
```

## See its intent

`lidra intent` prints the goals, rules and choices of a file with the code that keeps each and the tests that prove it:

```console
$ lidra intent hello.lid
module Hello: Greet someone. The smallest useful program.
  rule somebody: With no name given, it greets the world.
    kept by fn greetings
    proved by the test on line 14
```

This is the view a reviewer reads. It answers what the program promises without showing how.

## See what no test runs

`lidra cover` runs the tests and lists the code they never reach:

```console
$ lidra cover hello.lid
Rules     1 of 1 have a test that runs the code that keeps them
Lines     75%    3 of 4
Branches  100%   2 of 2

Never run:
  hello.lid:15 fn main
    Nothing here gives it a reason. Test it, or remove it.
```

Tests cannot call `main`, because `main` holds real access. That is the reason to keep `main` short and put the work in functions that take what they need as parameters, as `greetings` does. [Coverage and broken lines](../testing/coverage.md) explains the report.

## Build it

`lidra build` writes a native program beside the file:

```console
$ lidra build hello.lid
Built hello
```

```console
$ ./hello Ann
Hello, Ann!
```

`hello` is an ordinary program for the system you built it on, `hello.exe` on Windows. It needs neither `lidra` nor anything else installed, and you can hand it to somebody. `lidra build hello.lid --wasm` writes one `hello.wasm` file for the command line of any system instead. [Giving your program to someone](../platforms/distributing.md) covers the choices.

The tool keeps what it compiled in a folder named `.lidra` beside the file, so that the next run is fast. It is a cache: leave it out of version control.

## The commands at a glance

| Command | What it does |
| --- | --- |
| `lidra check hello.lid` | Puts the file in Lidra's layout, checks it, and runs the tests a change could affect |
| `lidra test hello.lid` | The same checks, and fails while a rule has no test |
| `lidra run hello.lid words` | Checks, tests, then runs the program with those words |
| `lidra build hello.lid` | Checks, then writes a native program |
| `lidra intent hello.lid` | Shows goals, rules and choices with their code and tests |
| `lidra cover hello.lid` | Lists what no test runs |
| `lidra guide` | Teaches the language in one page. `lidra guide List` shows a type, `lidra guide todo` a whole example |

## See also

- Next: [A tour of Lidra](tour.md)
- [Intent: goals, rules and choices](../guide/intent.md)
- [Functions and calls](../guide/functions.md)
- [Tests beside the code](../testing/short-tests.md)
- [The lidra command](../tool/overview.md)
- [Worked project: split a bill in the terminal](project-bill.md)
