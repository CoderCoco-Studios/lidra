---
prefix: OUT
---
# Outside

Status: approved by the owner.

## Context and Design Philosophy

Everything a Lidra program does to the world goes through an access that `main`
was given and handed on, as the [access
design](../access/access-design.md) says. This design says what each access
can do. Three things hold for all of them:

1. **It can be narrowed.** Code gets the least it needs: one folder, one address,
   one program.
2. **Everything can fail, and says so.** Each call lists its errors, and their words can be
   shown to a person as they are.
3. **It has a mock form**, so a test touches nothing real.

## Network: asking

| Code | Does |
|---|---|
| `net.get(address)` | Gives the answer's text |
| `net.post(address:, body:)` | Sends text, and gives the answer's text |
| `net.ask(Request.to(address, method:, headers:, body:))` | Any method and headers. Gives an `Answer` with `status`, `headers` and `body` as `Bytes` |
| `net.download(address:, into: writer)` | Passes a large answer on piece by piece |
| `net.connect(address)` | A line that stays open (a WebSocket), for `with` |
| `net.only("api.example.com")` | The same access, for that address alone |

`get` and `post` fail with `NetworkError(address:, status:, why:)` when nothing
answers, and also when the answer says something went wrong, such as 404. `ask`
gives such an answer back, for code that wants to look.

- `https` addresses are checked against the certificates the system trusts. There
  is no way to switch that off.
- A redirect outside what `only` allows fails. One to another host is followed
  without the headers and the body that were meant for the first.
- The names of headers that come are in small letters. A header that comes twice is
  one text, with a comma between, and `set-cookie` with a line break.
- An address that holds a name, a password or a space is refused, since programs
  disagree about where it leads.
- Nothing is given up on by itself. A limit is written with
  `clock.within(limit: 10.seconds, do: ask)`.
- An open line has `send(text)` and `messages()`, which a `for` goes through until the other
  side closes.

**Lidra borrows the secure part.** Encrypting traffic is the system's work, and
its updates fix it: WinHTTP on Windows, and libcurl on macOS and Linux, loaded
when `main` asks for a `system.Network`. In a trial, a 16 KB program fetched an `https`
page this way, and loading took 18 ms [R1]. macOS and most Linux systems have
libcurl. Where it is missing, the program says so, names the package, and ends
before `main` starts.

## Network: answering

```
fn answer(request: Request) -> Answer {
  match request.path {
    "/hello/{name}" => Answer.text("Hello, {name}!")
    _ => Answer.none()
  }
}

fn main(net: system.Network) {
  match net.serve(port: 8080, answer) {
    NetworkError as problem => system.exit(1, saying: problem.message)
  }
}
```

A program can be the server too. `answer` is a plain function, so tests call it
with `Request.to("/hello/you")` and need no network. A request also has a `query`, and
`Answer.text` takes a `kind`, such as `"text/html"`, and a `status`. Each request is a task, with a limit on how many run at
once. `answer` lists no errors: it must turn each into an `Answer`. A bug in it ends the
program, as a bug does everywhere.

`serve` listens to this machine only. `serve(port:, to: Everyone, answer)` opens
it to others. It speaks plain HTTP, and the usual front door, a proxy or a host's own,
adds the encryption.

## Files

| Code | Does |
|---|---|
| `read_text`, `read_bytes`, `write_text`, `write_bytes` | A whole file |
| `open`, `create`, `create_new`, `add_to`, `edit` | A file bit by bit, for `with` |
| `list(folder)`, `about(name)` | Names in a folder; a file's size and when it changed |
| `exists`, `copy`, `move`, `remove`, `make_folder` | What they say |
| `inside(folder)` | The same access, for that folder alone |
| `of_app("Todo")` | The folder where the system keeps what an app saves for this person |

**A write is whole or not at all.** `write_text` writes beside the old file and then
swaps the two, so a power cut leaves yesterday's list, not half of today's.

A write makes the folders its file goes in, on real and mock files alike, so
that no program has to make them first. A copy can be run or read by whoever could
run or read the old file.

`remove` takes one file or an empty folder. `remove_all(folder)` is a
separate name, so that nobody deletes a tree by a wrong word, and fails on an
access that was not made with `inside`.

A link that leads outside an `inside` folder is not followed.

### An open file

| Opened with | Gives | For |
|---|---|---|
| `files.open(name)` | `Reader` | Reading |
| `files.create(name)`, `files.add_to(name)` | `Writer` | Writing a file anew, or adding to its end |
| `files.create_new(name)` | `Writer` | The same, failing with `AlreadyThere` when a file has that name |
| `files.edit(name)` | `Editor` | Reading and changing any part of a file that is there |

| Code | On | Does |
|---|---|---|
| `file.lines()` | `Reader`, `Editor` | Goes through the lines from its place on |
| `file.read(4)` | `Reader`, `Editor` | Gives the next 4 bytes, or fewer at the end |
| `file.go_to(16)` | `Reader`, `Editor` | Moves to byte 16. The first byte is 0 |
| `file.place`, `file.size` | `Reader`, `Editor` | Where it is, and how many bytes the file has |
| `write`, `write_line`, `write_bytes` | `Writer`, `Editor` | Writes, in an `Editor` over what is at its place |
| `file.cut(at: 100)` | `Editor` | Drops everything from byte 100 on |
| `file.keep()` | `Writer`, `Editor` | Waits until the disk really has what was written |

```
fn set_score(files: system.Files, player: Int, score: Int) fails NoSuchFile, FileError {
  try with file = files.edit("scores.bin") {
    try file.go_to(player * 4)
    try file.write_bytes(Bytes.from_number(number: score, size: 4, order: Little))
  }
}
```

A place past the end is allowed. Nothing is read there, and a write there fills what
is between with zeros, as every system does. An `Editor` changes the file where it is,
so a power cut can leave a change half done.

## Settings

`words` are the command-line words, and `variable("HOME")` gives an
`Option<Text>`. `system` is `Linux`, `Mac`, `Windows` or `Web`.

## Random

`random.whole(1 to 6)`, `random.pick(from: list)`, `random.shuffled(list)`,
`random.bytes(16)`, and `random.id()`, a name nobody else will make. All come from
the system's secure source, so the same call is right for a game and for a secret key.
`system.Random.mock(seed: 1)` gives the same numbers each time.

An action cannot take an access, so a game that wants chance is given a number by
the job or function that chooses the action. For many numbers it is given one seed:
`Dice(seed)` is plain data, and `dice.rolled(1 to 6)` gives the number and the
dice to use next.

## Programs

```
const ran = try programs.run("git", words: ["status", "--short"])
```

`Ran` has `code`, `printed` and `complained`. A program that cannot be started is a
`ProgramError`; one that ends with another code than 0 is not, since many use the
code as an answer. Words go to the program one by one and no shell reads them, so a file named `; rm`
is only a name. `programs.start` gives a running program for `with`, whose lines can
be read as they come. `programs.only("git")` narrows it.

## Terminal

Beside `print` and `run`: `complain(text)` writes to standard error,
`ask("Name? ")` gives an `Option<Text>`, with `None` when input has ended, and
`lines()` goes through what is piped in.

## Mock forms

| Access | Mock |
|---|---|
| `system.Network` | `system.Network.mock([address: "text"], never_answers: [...])`, and `by: answer` for a function that answers all other addresses, or `services:` for [mock services](../testing/testing-design.md). Without any they fail. `net.asked()` lists the requests. The messages on a line that stays open are the lines of its text |
| `system.Files` | `system.Files.mock(["a.txt": "hello"])`, with `full: true` for a disk with no room |
| `system.Random` | `system.Random.mock(seed: 1)` |
| `system.Programs` | `system.Programs.mock(["git status": Ran(...)])` |
| `system.Settings` | `system.Settings.mock(words: [...], variables: [...])` |

In a `typing` test every access is a mock and reaches nothing.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Secure connections | The system's | Pack a library into each program | Every program would need building again for each security fix |
| | | Write one | Too easy to get wrong |
| A 404 from `get` | An error | An answer to look at | Code that forgets to look would treat an error page as the data |
| Trust checks | Always on | A switch | The switch is found in finished programs again and again |
| Who a server listens to | This machine, unless told | Everyone | Opening a machine to others should be written out |
| Being a server | In | A library | A web page's program needs one, and Lidra's page layer needs most of it already |
| Writing a file | Swapped in whole | In place | Half a file is worse than an old one |
| A folder that is not there | A write makes it | An error | Every program that saves would check for it first, and a forgotten check shows only on another person's machine |
| Ways to open a file | A function for each | One function with letters, as `"r+"` | The letters have to be known by heart, and one type for all would offer writing to a file that is only read |
| Kinds of chance | One, secure | A quick one and a secure one | The quick one ends up guarding passwords |
| Starting programs | A name and words | A line for a shell | A shell gives a file's name the power to run things |

## Open Questions & Future Decisions

### Deferred
1. Watching a folder for changes.
2. Plain sockets, mail and other protocols: libraries.
3. Serving with encryption, and WebSockets on the serving side.
4. The network for a `.wasm` file for the command line ([wasm](../wasm/wasm-design.md)).
5. Reaching the network and running programs on Windows, and trying the files there:
   phase 9, with publishing. macOS shares the Linux code, and is tried then too.

## References

- R1: [docs/trials/net.c](../../trials/net.c), one Linux machine, libcurl 8.5.
