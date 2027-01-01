---
title: Files
summary: The Files access and everything it gives: whole files, open files for with, folders, narrowing to one folder, and the file errors.
---

A Lidra program reads and writes files only through a `system.Files` value. `system.Files` is an access: `main` asks for it as an input and hands it on to the functions that need it, as [Access](../guide/access.md) describes. A function that was given no `system.Files` cannot touch the disk, and its signature shows that.

Three things hold for everything on this page:

1. **It can be narrowed.** `files.inside("reports")` gives the same access for one folder alone.
2. **Everything can fail, and says so.** Each call lists its errors, whose messages can be shown to a person as they are.
3. **It has a mock form.** `system.Files.mock(...)` gives a `system.Files` that lives in memory, so a test touches no disk.

## How to read the signatures

Signatures are shown as the library declares them in `core.lid`. `fn Files.read_text(name: Text) -> Text fails NoSuchFile, FileError` is a method: with `files: system.Files` you write `files.read_text("notes.txt")`. A signature without parentheses, such as `fn Reader.size -> Int`, is read without them: `file.size`. A call that lists errors after `fails` needs `try` or `match`.

## Summary

| To | Write | Gives |
| --- | --- | --- |
| Read a whole file | [`read_text`](#filesread_text), [`read_bytes`](#filesread_bytes) | `Text`, `Bytes` |
| Save a whole file | [`write_text`](#fileswrite_text), [`write_bytes`](#fileswrite_bytes) | |
| Read a file bit by bit | [`open`](#filesopen) | [`Reader`](#reader) |
| Write a file anew, bit by bit | [`create`](#filescreate), [`create_new`](#filescreate_new) | [`Writer`](#writer) |
| Add to the end of a file | [`add_to`](#filesadd_to) | [`Writer`](#writer) |
| Change parts of a file | [`edit`](#filesedit) | [`Editor`](#editor) |
| Look around | [`list`](#fileslist), [`exists`](#filesexists), [`about`](#filesabout) | `List<Text>`, `Bool`, [`About`](#about) |
| Tidy up | [`make_folder`](#filesmake_folder), [`copy`](#filescopy), [`move`](#filesmove), [`remove`](#filesremove), [`remove_all`](#filesremove_all) | |
| Hand on one folder only | [`inside`](#filesinside) | `system.Files` |
| Use the folder the system keeps for an app | [`of_app`](#filesof_app) | `system.Files` |
| Stand in for the disk in a test | [`system.Files.mock`](#filesmock) | `system.Files` |

| Error | Fields | Means |
| --- | --- | --- |
| [`NoSuchFile`](#nosuchfile) | `name` | There is no file or folder of that name |
| [`AlreadyThere`](#alreadythere) | `name` | `create_new` found a file of that name |
| [`FileError`](#fileerror) | `name`, `why` | Anything else: no permission, a full disk, a name outside the folder, bytes that are no text |

## Names of files

A name is a path written with `/` on every system, Windows included. It is looked for from the folder the program was started in, and may be absolute. A `system.Files` made by `inside` or `of_app` looks from its own folder and refuses every name that leads out of it.

On Windows, a name that the system cannot hold, such as `a:b` or `con`, gives a `FileError` there.

## Where it runs

| Place | A `system.Files` reaches |
| --- | --- |
| Native program (Linux, Windows) | The disk, with the rights of the person who runs the program |
| Web page (`lidra build --page`) | A private folder that the browser keeps for this page |
| `.wasm` file for the command line (`lidra build --wasm`) | The folders that the host was told to give |
| Phone | A private folder of the app, which goes when the app is removed |

The examples are fragments of the programs `notes.lid`, `open_files.lid` and `saved.lid`. They were run as native programs in an empty folder. Each fragment is followed by what it prints.

## Files

```lidra
export type Files native
```

The access to files. `main` receives one by asking for it:

```lidra
fn main(terminal: system.Terminal, files: system.Files) fails NoSuchFile, FileError {
  try files.write_text(name: "notes/today.txt", text: "Milk\nTea\n")
  terminal.print(try files.read_text("notes/today.txt"))
```

```text
Milk
Tea

```

A `system.Files` is not data: it cannot be compared, written as JSON or kept in an app's state.

### Files.read_text

```lidra
fn Files.read_text(name: Text) -> Text fails NoSuchFile, FileError
```

Gives the whole file as text.

Fails: `NoSuchFile(name)` when there is none. `FileError(name, why)` when it cannot be read, when the name is a folder, and when its bytes are not UTF-8 text.

```lidra
match files.read_text("nowhere.txt") {
  text => terminal.print(text)
  NoSuchFile as problem => terminal.print(problem.message)
  FileError as problem => terminal.print(problem.message)
}
```

```text
There is no file called nowhere.txt.
```

A file whose bytes are not text is refused, here in a test with a mock:

```lidra
test {
  const files = system.Files.mock()
  files.write_bytes(name: "mark.bin", bytes: Bytes.from_list([255, 254]))
  as_text(files) == "mark.bin could not be used: it is not UTF-8 text."
}
```

### Files.read_bytes

```lidra
fn Files.read_bytes(name: Text) -> Bytes fails NoSuchFile, FileError
```

Gives the whole file as [`Bytes`](bytes.md), whatever it holds.

Fails: `NoSuchFile(name)`, `FileError(name, why)`.

```lidra
const bytes = try files.read_bytes("notes/today.txt")
terminal.print("{bytes.count} bytes")
```

```text
9 bytes
```

### Files.write_text

```lidra
fn Files.write_text(name: Text, text: Text) fails FileError
```

Saves a text as the whole file, in place of what was there.

The write is whole or not at all: it writes beside the old file and then swaps the two, so a power cut leaves either the old file or the new one, never half of one (`OUT-021`). It also makes the folders that the file goes in, so no program has to make them first.

Fails: `FileError(name, why)`.

:::why
Half a file is worse than an old one, so a whole-file write is swapped in. A missing folder is made, because otherwise every program that saves would check for it first, and a forgotten check shows only on another person's machine.
:::

### Files.write_bytes

```lidra
fn Files.write_bytes(name: Text, bytes: Bytes) fails FileError
```

Saves bytes as the whole file, with the same promise as `write_text`.

Fails: `FileError(name, why)`.

```lidra
try files.write_bytes(
  name: "notes/mark.bin",
  bytes: Bytes.from_list([80, 75, 3, 4]),
)
```

### Files.list

```lidra
fn Files.list(folder: Text) -> List<Text> fails NoSuchFile, FileError
```

Gives the names in a folder, sorted, without the folder in front. Folders inside it are listed by name too. The order is by name on every system, not as the system happens to give it.

Fails: `NoSuchFile(folder)`, `FileError(folder, why)`.

```lidra
terminal.print((try files.list("notes")).join(", "))
```

```text
mark.bin, today.txt
```

### Files.exists

```lidra
fn Files.exists(name: Text) -> Bool fails FileError
```

Says whether a file or folder of that name is there.

Fails: `FileError(name, why)` when the system cannot say, for example for a name outside an `inside` folder.

```lidra
if try files.exists("notes/today.txt") { terminal.print("it exists") }
if not (try files.exists("notes/tomorrow.txt")) {
  terminal.print("tomorrow does not")
}
```

```text
it exists
tomorrow does not
```

### Files.about

```lidra
fn Files.about(name: Text) -> About fails NoSuchFile, FileError
```

Gives an [`About`](#about): the size of a file or folder, when it last changed, and whether it is a folder.

Fails: `NoSuchFile(name)`, `FileError(name, why)`.

```lidra
const about = try files.about("notes/today.txt")
terminal.print("{about.size}")
if not about.is_folder { terminal.print("a file") }
if (try files.about("notes")).is_folder { terminal.print("a folder") }
```

```text
9
a file
a folder
```

### Files.make_folder

```lidra
fn Files.make_folder(name: Text) fails FileError
```

Makes a folder, and the folders above it that are missing. A write makes its folders by itself, so you need this only for a folder that stays empty.

Fails: `FileError(name, why)`.

### Files.copy

```lidra
fn Files.copy(from: Text, to: Text) fails NoSuchFile, FileError
```

Copies a file. The copy can be run or read by whoever could run or read the old file.

Fails: `NoSuchFile(from)`. `FileError(name, why)`, where `name` is the one of the two that the trouble is with.

### Files.move

```lidra
fn Files.move(from: Text, to: Text) fails NoSuchFile, FileError
```

Moves a file to another name, which also renames it.

Fails: `NoSuchFile(from)`, `FileError(name, why)`.

```lidra
try files.make_folder("old/2026")
try files.copy(from: "notes/today.txt", to: "old/2026/today.txt")
try files.move(from: "notes/mark.bin", to: "old/mark.bin")
terminal.print((try files.list("old")).join(", "))
terminal.print((try files.list("notes")).join(", "))
```

```text
2026, mark.bin
today.txt
```

### Files.remove

```lidra
fn Files.remove(name: Text) fails NoSuchFile, FileError
```

Removes one file, or one empty folder.

Fails: `NoSuchFile(name)`. `FileError(name, why)`, for example for a folder that still holds something.

```lidra
match files.remove("old") {
  NoSuchFile as problem => terminal.print(problem.message)
  FileError as problem => terminal.print(problem.message)
}
```

```text
old could not be used: directory not empty.
```

### Files.remove_all

```lidra
fn Files.remove_all(folder: Text) fails NoSuchFile, FileError
```

Removes a folder with everything it holds.

It works only on a `system.Files` made by `inside` or `of_app` (`OUT-022`). On the access that `main` was given it fails, so that a wrong word cannot delete a tree anywhere on the disk.

Fails: `NoSuchFile(folder)`, `FileError(folder, why)`.

```lidra
match files.remove_all("old") {
  NoSuchFile as problem => terminal.print(problem.message)
  FileError as problem => terminal.print(problem.message)
}
```

```text
old could not be used: only a Files made by inside or of_app can remove all of a folder.
```

```lidra
try files.inside("old").remove_all("2026")
```

:::why
`remove_all` is a separate name from `remove`, so that nobody deletes a tree by a wrong word, and it asks for a narrowed access, so that the tree is one the program was meant to own.
:::

### Files.inside

```lidra
fn Files.inside(folder: Text) -> system.Files
```

Gives the same access for that folder alone. Names are then looked for from that folder, and a name that leads out of it, by `..`, by an absolute path or by a link, fails with `FileError` (`OUT-023`). The call itself cannot fail: the folder need not exist yet.

Hand this to code that needs one folder, so that its signature says how far it reaches. `inside` can be called again on the result to narrow it further.

```lidra
const notes = files.inside("notes")
terminal.print(try notes.read_text("today.txt"))
match notes.read_text("../old/mark.bin") {
  text => terminal.print(text)
  NoSuchFile as problem => terminal.print(problem.message)
  FileError as problem => terminal.print(problem.message)
}
```

```text
Milk
Tea

../old/mark.bin could not be used: it is outside the folder notes.
```

### Files.of_app

```lidra
fn Files.of_app(name: Text) -> system.Files
```

Gives the `system.Files` of the folder in which the system keeps what an app of that name saves for this person. The folder is made when it is first written to (`OUT-024`).

| System | Folder |
| --- | --- |
| Linux | `$XDG_DATA_HOME/name`, or `~/.local/share/name` |
| macOS | `~/Library/Application Support/name` |
| Windows | `%APPDATA%\name` |
| A mock | `apps/name` |

The name is one folder's name: it may not be empty, start with a dot, or hold `/` or `:`. The call itself cannot fail. A wrong name, or a call on a `system.Files` that `inside` has narrowed, shows as a `FileError` at the first use.

```lidra
fn remember(files: system.Files, note: Text) fails FileError {
  try files.of_app("notes-example").write_text(name: "last.txt", text: note)
}
test {
  const files = system.Files.mock()
  remember(files, note: "Milk")
  files.read_text("apps/notes-example/last.txt") == "Milk"
  files.of_app("notes-example").list(".") == ["last.txt"]
}
```

```lidra
test tried(
  files: system.Files.mock(),
  called: "a/b",
) == "last.txt could not be used: that is not a name an app can have."
test tried(
  files: system.Files.mock().inside("data"),
  called: "notes",
) == "last.txt could not be used: what apps save is outside its folder."
```

### Files.mock

```lidra
fn mock_files(files: Map<Text, Text> = [:], full: Bool = false) -> system.Files
```

Gives a `system.Files` that lives in memory, for tests. It is declared as `mock_files` and called as `system.Files.mock(...)`.

`files` maps names to the text each file starts with. With `full: true` every write fails as a full disk does (`OUT-061`). Everything on this page works on a mock, including open files, folders and `inside`.

Only a test can make one. Elsewhere the checker says `only a test has mocks. Code is given its system.Files by whoever calls it`.

```lidra
fn shout(files: system.Files, name: Text) -> Text fails NoSuchFile, FileError {
  const text = try files.read_text(name)
  try files.write_text(name: "loud/{name}", text: text.uppercase())
  text.uppercase()
}
test {
  const files = system.Files.mock(["a.txt": "hello"])
  shout(files, name: "a.txt") == "HELLO"
  files.read_text("loud/a.txt") == "HELLO"
  files.list("loud") == ["a.txt"]
}
test shout(files: system.Files.mock(), name: "a.txt") fails NoSuchFile("a.txt")
```

```console
$ lidra test notes.lid
OK: 1 module, 3 functions, 3 tests (3 run)
```

## Open files

A whole-file read or write holds the file in memory. For a big file, or for changing a part of one, you open it. Other languages open a file with a letter such as `"r"` or `"a"`. Lidra has a function for each way, and each gives a type that offers only what that way allows.

| To | Write | Gives | Elsewhere |
| --- | --- | --- | --- |
| Read | `files.open(name)` | `Reader` | `"r"` |
| Write a new file, or replace the old one | `files.create(name)` | `Writer` | `"w"` |
| Add to the end | `files.add_to(name)` | `Writer` | `"a"` |
| Change parts of a file | `files.edit(name)` | `Editor` | `"r+"` |
| Write only if no such file exists | `files.create_new(name)` | `Writer` | `"x"` |

An open file must be closed, so only a `with` can name one. `with` closes it however its block is left: at its end, by `return`, by an error, or by a bug. Closing can fail too, so a `with` counts as a call that can fail with what its opening and its closing can, and stands after `try` or `match`. [Opening and closing with `with`](../guide/closing-things.md) describes the statement.

```lidra
try with file = files.create("list.txt") {
  try file.write("Tea")
  try file.write_line(", green")
  try file.write_bytes("Milk\n".bytes)
  try file.keep()
}
```

Opening a file outside a `with` is refused:

```text
open_files.lid:60:9: files.create_new("list.txt") gives a Writer, which must be closed, so only a with can open it
```

:::why
One function with letters would need the letters known by heart, and one type for every way would offer writing on a file that is only read.
:::

### Files.open

```lidra
fn Files.open(name: Text) -> Reader fails NoSuchFile, FileError
```

Opens a file for reading and gives a [`Reader`](#reader), for `with`.

Fails: `NoSuchFile(name)`, `FileError(name, why)`.

```lidra
fn longest(files: system.Files, name: Text) -> Text
  fails NoSuchFile, FileError
{
  var found = ""
  try with file = files.open(name) {
    for line in try file.lines() {
      if line.characters.count > found.characters.count { found = line }
    }
  }
  found
}
test longest(
  files: system.Files.mock(["a.txt": "tea\nmilk\nrye"]),
  name: "a.txt",
) == "milk"
test longest(
  files: system.Files.mock(),
  name: "a.txt",
) fails NoSuchFile("a.txt")
```

### Files.create

```lidra
fn Files.create(name: Text) -> Writer fails FileError
```

Opens a file for writing and gives a [`Writer`](#writer), for `with`. A file of that name is replaced, and a missing one is made.

Fails: `FileError(name, why)`.

One `with` can open several files. The last one opened is closed first:

```lidra
try with old = files.open("list.txt"), copy = files.create("copy.txt") {
  for line in try old.lines() { try copy.write_line(line.uppercase()) }
}
terminal.print(try files.read_text("copy.txt"))
```

```text
TEA, GREEN
MILK

```

### Files.add_to

```lidra
fn Files.add_to(name: Text) -> Writer fails FileError
```

Opens a file for writing at its end and gives a [`Writer`](#writer), for `with`. What the file holds stays, and a missing file is made.

Fails: `FileError(name, why)`.

```lidra
fn log(files: system.Files, line: Text) fails FileError {
  try with file = files.add_to("log.txt") { try file.write_line(line) }
}
```

```lidra
try log(files, line: "started")
try log(files, line: "stopped")
terminal.print(try files.read_text("log.txt"))
```

```text
started
stopped

```

### Files.create_new

```lidra
fn Files.create_new(name: Text) -> Writer fails AlreadyThere, FileError
```

Opens a new file for writing and gives a [`Writer`](#writer), for `with`. When a file has that name, it fails and changes nothing, also when two programs try at once (`OUT-026`).

Fails: `AlreadyThere(name)`, `FileError(name, why)`.

```lidra
match with file = files.create_new("list.txt") { try file.write("new") } {
  AlreadyThere as problem => terminal.print(problem.message)
  FileError as problem => terminal.print(problem.message)
}
```

```text
There is already a file called list.txt.
```

### Files.edit

```lidra
fn Files.edit(name: Text) -> Editor fails NoSuchFile, FileError
```

Opens a file that is there for reading and changing, and gives an [`Editor`](#editor), for `with`.

Fails: `NoSuchFile(name)`, `FileError(name, why)`.

```lidra
match with file = files.edit("none.txt") { try file.cut(at: 0) } {
  NoSuchFile as problem => terminal.print(problem.message)
  FileError as problem => terminal.print(problem.message)
}
```

```text
There is no file called none.txt.
```

## Reader

```lidra
export type Reader native
```

A file open for reading. It remembers its place, a number of bytes from the start, the first byte being 0.

The fragments below read `list.txt`, which holds `Tea, green` and `Milk`, each with a line end: 16 bytes.

### Reader.lines

```lidra
fn Reader.lines() -> Lines
```

Gives the lines from its place on, for a `for` to go through. Each line comes without its line end. The file is read as the loop goes, not all at once.

Going through the lines can fail with `FileError`, so the `for` says `try`: `for line in try file.lines() { ... }`.

### Reader.read

```lidra
fn Reader.read(count: Int) -> Bytes fails FileError
```

Gives the next `count` bytes and moves the place past them. At the end of the file it gives fewer, and then none.

Fails: `FileError(name, why)`.

### Reader.go_to

```lidra
fn Reader.go_to(place: Int) fails FileError
```

Moves to a byte of the file. A place past the end is allowed, and nothing is read there.

Fails: `FileError(name, why)`.

### Reader.place

```lidra
fn Reader.place -> Int
```

Gives where it is, in bytes from the start. Read without parentheses.

### Reader.size

```lidra
fn Reader.size -> Int
```

Gives how many bytes the file has. Read without parentheses.

```lidra
try with file = files.open("list.txt") {
  terminal.print("{file.size} bytes, at {file.place}")
  const three = try file.read(3)
  terminal.print("{try three.to_text()}, now at {file.place}")
  try file.go_to(5)
  for line in try file.lines() { terminal.print(line) }
  terminal.print("at {file.place}")
  terminal.print("{(try file.read(4)).count} bytes at the end")
}
```

```text
16 bytes, at 0
Tea, now at 3
green
Milk
at 16
0 bytes at the end
```

## Writer

```lidra
export type Writer native
```

A file open for writing, from `create`, `create_new` or `add_to`. Everything it writes goes to the end.

### Writer.write

```lidra
fn Writer.write(text: Text) fails FileError
```

Writes a text, with no line end after it.

Fails: `FileError(name, why)`.

### Writer.write_line

```lidra
fn Writer.write_line(text: Text) fails FileError
```

Writes a text and a line end. Lidra writes `\n` on every system.

Fails: `FileError(name, why)`.

### Writer.write_bytes

```lidra
fn Writer.write_bytes(bytes: Bytes) fails FileError
```

Writes bytes as they are.

Fails: `FileError(name, why)`.

### Writer.keep

```lidra
fn Writer.keep() fails FileError
```

Returns when the disk really has what was written so far. Without it, the system may hold a write back for a moment.

Fails: `FileError(name, why)` when the disk could not take it.

## Editor

```lidra
export type Editor native
```

A file open for reading and changing, from `edit`. It has everything a `Reader` has, and writes over what is at its place.

An `Editor` changes the file where it is, so a power cut can leave a change half done. `write_text` and `write_bytes` on `system.Files` never do.

### Editor.lines

```lidra
fn Editor.lines() -> Lines
```

Gives the lines from its place on, as [`Reader.lines`](#readerlines) does.

### Editor.read

```lidra
fn Editor.read(count: Int) -> Bytes fails FileError
```

Gives the next `count` bytes, or fewer at the end, and moves past them.

Fails: `FileError(name, why)`.

### Editor.go_to

```lidra
fn Editor.go_to(place: Int) fails FileError
```

Moves to a byte of the file. A place past the end is allowed. A write there fills what is between with zeros, as every system does.

Fails: `FileError(name, why)`.

### Editor.place

```lidra
fn Editor.place -> Int
```

Gives where it is, in bytes from the start.

### Editor.size

```lidra
fn Editor.size -> Int
```

Gives how many bytes the file has.

### Editor.write

```lidra
fn Editor.write(text: Text) fails FileError
```

Writes a text over what is at its place, and moves past it. The file grows where the write passes its end.

Fails: `FileError(name, why)`.

### Editor.write_line

```lidra
fn Editor.write_line(text: Text) fails FileError
```

Writes a text and a line end over what is at its place.

Fails: `FileError(name, why)`.

### Editor.write_bytes

```lidra
fn Editor.write_bytes(bytes: Bytes) fails FileError
```

Writes bytes over what is at its place.

Fails: `FileError(name, why)`.

### Editor.cut

```lidra
fn Editor.cut(at: Int) fails FileError
```

Drops everything from that byte on, so that the file has `at` bytes.

Fails: `FileError(name, why)`.

### Editor.keep

```lidra
fn Editor.keep() fails FileError
```

Returns when the disk really has what was written.

Fails: `FileError(name, why)`.

This changes `green` to `black`, cuts the rest, adds a mark, reads the result, and then writes past the end:

```lidra
try with file = files.edit("list.txt") {
  try file.go_to(5)
  try file.write("black")
  try file.cut(at: 10)
  try file.write_line("!")
  try file.go_to(0)
  terminal.print(try file.read(file.size).to_text())
  try file.go_to(14)
  try file.write("x")
  try file.keep()
  terminal.print("{file.size} bytes")
}
terminal.print((try files.read_bytes("list.txt")).to_hex())
```

```text
Tea, black!

15 bytes
5465612c20626c61636b210a000078
```

The last line shows the two zero bytes that fill the gap before `x`. [Bytes](bytes.md) shows how to read and write numbers at a place.

## Lines

```lidra
export type Lines native
```

What `lines()` gives on a `Reader` or an `Editor`. It has no functions of its own: a `for` goes through it and gets each line as a `Text`. Because reading can fail on the way, the `for` needs `try`. Without it the checker says:

```text
open_files.lid:6:17: file.lines() can fail with FileError, so it needs try or match
```

## About

```lidra
export type About {
  size: Int
  changed: Time
  is_folder: Bool
}
```

What [`files.about`](#filesabout) gives: the size in bytes, the moment of the last change as a [`Time`](time.md#time), and whether the name is a folder.

## Errors

### NoSuchFile

```lidra
export error NoSuchFile(name: Text) "There is no file called {name}."
```

There is no file or folder of that name. `name` is the name as it was given.

### AlreadyThere

```lidra
export error AlreadyThere(name: Text) "There is already a file called {name}."
```

Given by [`create_new`](#filescreate_new) when a file has that name.

### FileError

```lidra
export error FileError(name: Text, why: Text) "{name} could not be used: {why}."
```

Any other trouble with a file. `why` is the system's own words in small letters, such as `permission denied`, `directory not empty` or `no space left on device`, or Lidra's own, such as `it is not UTF-8 text` and `it is outside the folder notes`.

With a mock made with `full: true`:

```lidra
test {
  const files = system.Files.mock(["a.txt": "hello"], full: true)
  match shout(files, name: "a.txt") {
    _ => false
    NoSuchFile => false
    FileError as problem => problem.message == "loud/a.txt could not be used: no space left on device."
  }
}
```

`main` itself lists no errors. A small program passes file errors on with `try` to one `match` in `main`, which ends the program with `system.exit(1, saying: problem.message)`.

:::planned
Not in Lidra 0.2.0: watching a folder for changes. Today a program lists the folder again with `list` and `about`.
:::

## See also

- [Access: what a program can reach](../guide/access.md): how `main` hands `system.Files` on
- [Opening and closing with `with`](../guide/closing-things.md): the statement that closes a file
- [Bytes](bytes.md): single bytes and numbers in a file
- [Stand-ins for files, clock and network](../testing/stand-ins.md): `system.Files.mock` in tests
- [JSON](json.md): turning the text of a file into values
- [Linux, Windows and macOS](../platforms/systems.md): what differs between systems
