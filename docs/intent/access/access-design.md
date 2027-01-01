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
3. **Only `main` ends a program.** Everything else can be called by a test or by another program.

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
fn main(terminal: system.Terminal, settings: system.Settings) {
  match report(settings.words) {
    line => terminal.print(line)
    NobodyPays as problem => system.exit(2, saying: problem.message)
    BadAmount as problem => system.exit(3, saying: problem.message)
  }
}
```

- **Only `main` can exit**, and not from a function value or a `together` block in it. Any other
  function gives back an error, so it can be tested, and a library never ends the
  program that uses it.
- **It tidies up first**, as `return` does: what a `with` opened is closed, and everything
  printed is written out.
- **It can stand wherever a value is expected**, as `fail` can, because nothing after it runs.
- **A code is from 0 to 125.** Shells use those above for their own messages, and Wasmtime refuses them. The
  checker refuses another number written in the code. One worked out while running is a bug.
- **With a screen** it is the same. Closing the app lets `main` go on after `screen.run`. The words go to standard error, which is the log on a phone
  and the console on a page.

A program with many calls that can fail does its work in one function that lists the
errors, and its `main` is one `match`.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Errors from `main` | None; each is handled, and `system.exit` gives the code | Listed after `fails`, always ending with code 1 | A script could not tell one failure from another |
| | | Any error ends the program | An error nobody thought of would no longer be seen by the checker |
| Where the exit call lives | In `system` | On the terminal | Every function given a terminal would seem able to end the program, and one with only a screen would need a terminal |
| Who may exit | `main` | Any function | A test of that function would end too, and its first line would not say that it may never come back |
| Code of a bug | 101, as in Rust | 1 | 1 is the code programs choose most, so a script could not tell a refusal from a fault |
| The name of an access | With `system.` everywhere | Only on `main` | One thing would have two names |
| | | Plain names | Nothing in the code says where an access comes from or which others there are |
| | | One `system` handed to `main` | The first line would no longer say what the program reaches |

## Open Questions & Future Decisions

### Deferred
1. An app that closes itself from an action, and the code it then ends with.
