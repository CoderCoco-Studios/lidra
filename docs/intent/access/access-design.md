---
prefix: ACCESS
---
# Access

Status: waits for the owner's approval. Examples in the other designs take this form when it is built.

## Context and Design Philosophy

A program touches the world only through what `main` is given, and tells the world how it
went with one number when it ends. Three things lead:

1. **Nothing is magic.** Each access names where it comes from, and one command lists them all.
2. **No error leaves unseen.** `main` is the last function, so it handles whatever is left.
3. **No function ends the program unseen.** One that can says so on its first lines, with the codes.

## What there is

| Access | For |
|---|---|
| `system.Terminal` | Printing and reading lines |
| `system.Screen` | Showing views and taking presses |
| `system.Files` | Reading and writing files |
| `system.Network` | Other machines |
| `system.Clock` | The time, and waiting |
| `system.Random` | Numbers nobody can predict |
| `system.Settings` | Environment variables and command-line words |
| `system.Programs` | Starting other programs |
| `system.Agents` | Letting an AI application use the program |

`main` asks for what it needs, `fn main(terminal: system.Terminal, files: system.Files)`,
so one line says all the program can reach through Lidra. Only `main` receives access,
and hands it on. It can hand on less: `files.inside("reports")` reaches only that
folder, and `net.only("api.example.com")` only that address.

**`system` is where access comes from.** It is built in and needs no import. An access is
written with it everywhere: in `main`, in every other function, in a type such as
`Option<system.Files>`, and for a mock, `system.Files.mock()`. What an access gives
back, such as a `Request` or a `FileError`, is ordinary data and has a plain name. So a
program may call a type of its own `Clock`, but nothing of its own `system`.
`lidra guide system` lists what is in it, and so does the message when `main` asks for
something else.

## How a program ends

| What happens | Exit code |
|---|---|
| `main` reaches its end, or a `return` | 0 |
| `system.exit(2)` | 2 |
| `system.exit(2, saying: "Nobody pays.")` | 2, after writing the words to standard error |
| A [bug](../errors/errors-design.md#bugs) | 101 |

`main` lists no errors, so it deals with each one:

```
fn cents(word: Text) -> Int exits 3 {
  match Int(word) {
    number => number
    NotANumber as problem => system.exit(3, saying: problem.message)
  }
}

fn main(terminal: system.Terminal, settings: system.Settings) exits 2, 3 {
  match split(cents(settings.words.first() else ""), people: settings.words.count - 1) {
    shares => terminal.print("{shares}")
    NobodyPays as problem => system.exit(2, saying: problem.message)
  }
}
```

- **Any function can exit, and says so.** After `exits` comes every code it can end the program with, by
  itself or through a function it calls. So the first line of `main` lists every code of the program.
  The list is exact, like `fails`: a code that is missing and one that can never happen are both errors.
- **A call needs nothing.** There is no `try`, because nothing comes back to be handled.
- **A code is from 0 to 125.** Shells use those above for their own messages, and Wasmtime refuses them. One worked out
  while running, such as the code of another program, needs a range: `exits 0 to 125`. Outside its range it is a bug.
- **It tidies up first.** What every `with` opened is closed, other tasks are stopped, and everything
  printed is written out.
- **It can stand wherever a value is expected**, as `fail` can, because nothing after it runs.
- **A function value** does not show its codes in its type, as it does not show its access. They count for the function that
  makes or names it.
- **In a `together` block** it acts as an error does: it counts only if no earlier task failed or exited.
- **With a screen** it is the same. The words go to standard error, which is the log on a phone and the
  console on a page. An `action` or a `view` cannot exit, since a run is replayed from its actions; a job can.
- **A library for another language** cannot be exported with a function that exits, which would end its caller.

A test expects an exit as it expects an error, and any other exit fails it:

```
test cents("x") exits 3
```

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Errors from `main` | None; each is handled, and `system.exit` gives the code | Listed after `fails`, always ending with code 1 | A script could not tell one failure from another |
| | | Any error ends the program | An error nobody thought of would no longer be seen by the checker |
| Where the exit call lives | In `system` | On the terminal | Every function given a terminal would seem able to end the program, and one with only a screen would need a terminal |
| Who may exit | Any function, listed after `exits` | Only `main` | An error deep inside would be passed up through every function between |
| | | Any function, not listed | A reader, and a test, would not know that a call may never come back |
| How far `exits` goes | Up to `main` | Only where `system.exit` stands | The caller, who needs to know, would have to look into every function it calls |
| Code of a bug | 101, as in Rust | 1 | 1 is the code programs choose most, so a script could not tell a refusal from a fault |
| The name of an access | With `system.` everywhere | Only on `main` | One thing would have two names |
| | | Plain names | Nothing in the code says where an access comes from or which others there are |
| | | One `system` handed to `main` | The first line would no longer say what the program reaches |

## Open Questions & Future Decisions

### Deferred
1. An app that closes itself from an action, and the code it then ends with.
