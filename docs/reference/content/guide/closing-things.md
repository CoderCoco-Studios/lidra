---
title: "Opening and closing with `with`"
summary: How a with block opens a file, connection or running program, names it for the block, and closes it however the block is left.
---

Some things must be closed when you are done with them: a file that is open for reading line by line, a connection that stays open, a program that was started. Lidra has one construct for them. A `with` block opens such a thing, gives it a name for the length of the block, and closes it when the block is left, in whatever way that happens.

There is no `finally`, no `defer`, and no `close()` to call. Forgetting to close is not possible, because the only way to name an open thing is a `with`.

You need `with` less often than you might expect. Reading or writing a whole file is one call, `files.read_text(name)` or `files.write_text(name:, text:)`, and nothing stays open. `with` is for work that goes through something bit by bit.

## A first `with`

```lidra
module Longest "Find the longest line of a file of any size."
  rule one_at_a_time "Only one line is held in memory at a time."

error NoName "Give the name of one file."

fn longest(files: system.Files, name: Text) -> Text fails NoSuchFile, FileError
  keeps one_at_a_time
{
  try with file = files.open(name) {
    var best = ""
    for line in try file.lines() {
      if line.characters.count > best.characters.count { best = line }
    }
    best
  }
}
test one_at_a_time {
  const files = system.Files.mock(["notes.txt": "milk\ngreen tea\neggs"])
  longest(files, name: "notes.txt") == "green tea"
}

fn run(
  terminal: system.Terminal,
  settings: system.Settings,
  files: system.Files,
)
  fails NoName, NoSuchFile, FileError
{
  const name = settings.words.first() else fail NoName
  terminal.print(try longest(files, name))
}

fn main(
  terminal: system.Terminal,
  settings: system.Settings,
  files: system.Files,
)
  exits 1
{
  match run(terminal, settings, files) {
    NoName | NoSuchFile | FileError as problem => system.exit(
      1,
      saying: problem.message,
    )
  }
}
```

```console
$ lidra run longest.lid notes.txt
green tea
$ lidra run longest.lid none.txt
There is no file called none.txt.
```

Read `with file = files.open(name) { ... }` as: open the file, call it `file` inside the braces, and close it after them.

Three things to notice:

- **The name lives only in the block.** `file` cannot be used after the closing brace.
- **A `with` gives the value of its block.** Here the last line of the block is `best`, so the `with` gives a `Text`, which is the function's result.
- **`try` stands before `with`.** Opening can fail, so the whole `with` is an expression that can fail, and it needs `try` or `match` like any call that can fail. No second `try` is written before `files.open`.

## What must be closed

These types of the standard library must be closed. A value of one of them is called *open* on this page.

| Type | Opened with | Closing it |
| --- | --- | --- |
| `Reader` | `files.open(name)` | Lets go of the file |
| `Writer` | `files.create(name)`, `files.create_new(name)`, `files.add_to(name)` | Writes out what is left, and can fail with `FileError` |
| `Editor` | `files.edit(name)` | Writes out what is left, and can fail with `FileError` |
| `Connection` | `net.connect(address)` | Closes the line |
| `Running` | `programs.start(name, words:)` | Ends the program |

[Files](../library/files.md), [Network](../library/network.md) and [Clock, random, environment and the rest](../library/system.md) describe what each one can do while it is open.

## Several things at once

One `with` can open several things, with commas between them:

```lidra
fn copy(files: system.Files, name: Text) -> Int fails NoSuchFile, FileError
  keeps from_one, line_by_line
{
  var written = 0
  try with source = files.open(name), target = files.create("{name}.numbered") {
    for position, line in try source.lines() {
      try target.write_line("{position + 1} {line}")
      written += 1
    }
  }
  written
}
```

```console
$ lidra run numbered.lid notes.txt
3 lines written to notes.txt.numbered
$ cat notes.txt.numbered
1 milk
2 green tea
3 eggs
```

They are opened from left to right and closed in the opposite order: the last one opened is closed first.

## However the block is left

A `with` closes what it named in every case:

| The block is left by | Then |
| --- | --- |
| Reaching its end | Closed, and the `with` gives the block's value |
| `return`, `break` or `continue` | Closed, and then the jump happens |
| An error from `fail` or `try` | Closed, and then the error is given back |
| A [bug](errors.md) | Closed, and then the bug takes effect |
| Its [task](at-once.md) being stopped | Closed, and nothing else of the task runs |

A `return` from inside the block is the usual way to stop early:

```lidra
fn first_with(files: system.Files, name: Text, word: Text) -> Option<Text>
  fails NoSuchFile, FileError
{
  try with file = files.open(name) {
    for line in try file.lines() {
      if line.contains(word) { return Some(line) }
    }
  }
  None
}
```

The file is closed before `first_with` returns the line, and the rest of the file is never read.

## Errors from a `with`

A `with` can fail with every error that its opening can give back, every error that its closing can give back, and whatever its block passes on with `try`. The checker treats all three alike. Leave out the `try`, and it lists them:

```text
log.lid:7:24: closing log can fail with FileError, and note does not list it
    const written = with log = files.add_to("app.log") {
                         ^
  rule says_so: A line that could not be written is reported, not lost in silence.
  module Log: Add a line to a log, and say plainly when that did not work.
```

Closing a `Writer` can fail because that is when the last of the data reaches the disk. On a full disk, the failure may show only then. This program handles it:

```lidra
fn write(files: system.Files, line: Text) fails FileError {
  try with log = files.add_to("app.log") { try log.write_line(line) }
}

fn note(files: system.Files, line: Text) -> Text
  keeps says_so
{
  match write(files, line) {
    FileError(why) => return "Not noted: {why}."
  }
  "Noted."
}
test note(files: system.Files.mock([:]), line: "started") == "Noted."
test says_so: note(
  files: system.Files.mock([:], full: true),
  line: "started",
) == "Not noted: no space left on device."
```

When both the block and the closing give back an error, the `with` gives back the block's. The first thing that went wrong is the one you hear of.

:::why
Closing could have been tied to memory: close the file when nothing holds it any longer. Lidra does not do that, because closing can fail and somebody should hear of it, and because a block shows exactly how long the file is open. `defer` and `finally` can be forgotten. A `with` cannot.
:::

## An open thing can only be named by `with`

The checker makes sure that every open thing has a `with` around it. Four mistakes are refused.

**Naming it with `const` or `var`.**

```lidra
  const file = try files.open(name)
```

```text
probe.lid:7:3: file holds a Reader, which must be closed, so only a with can name it
    const file = try files.open(name)
    ^
  module Probe: Read the first line of a file.
```

**Opening it in the middle of an expression.**

```text
probe.lid:6:44: files.open(name) gives a Reader, which must be closed, so only a with can open it
  ) -> Int fails NoSuchFile, FileError { try files.open(name).size }
                                             ^
  module Probe: Read the size of a file.
```

**Putting it in a list, map, queue or record.**

```text
probe.lid:6:16: a List<Reader> would hold a Reader, which must be closed, and only a with can hold that
    const open = try names.map(fn(name) { try files.open(name) })
                 ^
  module Probe: Open many files.
```

A record type with such a field is refused where it is declared: `Log's file must be closed, and only a with can hold that`.

**Using `with` for something that needs no closing.**

```text
probe.lid:7:19: with is for what must be closed, and this gives a Text
    try with text = files.read_text(name) { text.characters.count }
                    ^
  try: const text = files.read_text(name)
  module Probe: Read a file.
```

A `with` whose block is empty is refused too: `this with does nothing`.

## Handing an open thing to a function

Inside its block, an open thing is passed to functions like any other argument. A function that takes a `Reader` or a `Writer` parameter can read from it or write to it, and has nothing to close:

```lidra
fn count_lines(file: Reader) -> Int fails FileError {
  var count = 0
  for _ in try file.lines() { count += 1 }
  count
}

fn lines_in(files: system.Files, name: Text) -> Int
  fails NoSuchFile, FileError
{
  try with file = files.open(name) { try count_lines(file) }
}
```

A function can also give an open thing back as its result. Such a function is then itself called only at the head of a `with`, or as the result of another function of the same kind:

```lidra
fn opened(files: system.Files, name: Text) -> Reader
  fails NoSuchFile, FileError
{
  try files.open("{name}.txt")
}

fn size(files: system.Files, name: Text) -> Int fails NoSuchFile, FileError {
  try with file = opened(files, name) { file.size }
}
```

This is how you wrap opening in a function of your own, for example one that picks the folder or adds the file ending.

Using an open thing after its block has ended is a bug.

## Changing part of a file

An `Editor` reads and changes any part of a file that is there. It is opened and closed like the others:

```lidra
fn set_score(files: system.Files, player: Int, score: Int)
  fails NoSuchFile, FileError
{
  try with file = files.edit("scores.bin") {
    try file.go_to(player * 4)
    try file.write_bytes(Bytes.from_number(
      number: score,
      size: 4,
      order: Little,
    ))
  }
}
```

:::warning
`files.write_text` replaces a file whole or not at all: it writes beside the old file and then swaps the two. An `Editor` changes the file where it is, so a power cut can leave a change half done. Use `file.keep()` where you need to know that the disk has what was written.
:::

## Where `with` cannot stand

- **In a view.** A [view](../screens/views.md) describes a screen and opens nothing. Open files in a function or a job.
- **Around a call that should become a loop.** A [`recursive fn`](repeating.md) whose call to itself is its last step runs as a loop only when no `with` block is open around that call, since the block still has closing to do afterwards.

## What does not need `with`

- **Memory.** Values are freed after their last use, with nothing to write. See [Memory](memory.md).
- **Whole files.** `read_text`, `read_bytes`, `write_text` and `write_bytes` open and close by themselves.
- **Handles to another language's values.** A handle lets go of its value when nothing holds it any longer.
- **Queues.** A `Queue` is finished with `finish()`, not closed.

## See also

- [Statements](../reference/statements.md) and [Expressions](../reference/expressions.md) in the language reference, for the exact grammar of `with`
- [Files](../library/files.md), for `Reader`, `Writer` and `Editor`
- [Errors](errors.md), for `try`, `match` and `fails`
- [Doing things at once](at-once.md), for what happens when a task is stopped
- [Memory](memory.md), for what is freed without a `with`
- [Layout and naming conventions](style.md), the next page of the guide
