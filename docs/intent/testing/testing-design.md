---
prefix: TEST
---
# Testing

Status: approved by the owner.

## Context and Design Philosophy

[Short tests](../structure/structure-design.md) stand beside the code. This design adds
long ones, and mocks of whatever a program talks to.

A wrong mock hides a broken program, and AI agents make many: 36% of
their changes to tests added mocks, against 26% of others' [R1]. So:

1. **Mock at the edge.** The more of the real program a test runs, the more it proves.
2. **A mock is held to the real thing** wherever that can be checked.
3. **Every mock is listed.**

## A tests file

`shop.tests.lid` starts with `tests for Shop` and is the second half of `shop.lid`: it can use everything
there, `main` included, and proves its rules. Mocks, steps and swaps live only
in tests files, so a program's own file never holds a mock. `lidra check` finds the file by its name.

```
tests for Shop

import Bank from tests Payments

test paid_once: for any trouble: Trouble {
  const bank = Bank()
  const shop = main.start(net: system.Network.mock(services: [bank]))

  step "the bank has a bad day, and Ann presses Pay" {
    bank.becomes(trouble)
    shop.do(Press("Pay"))
    bank.paid.count <= 1
  }
  ...
}
```

The whole of it is in [the tea program](../../programs/tea/).

**Steps.** `step "words" { ... }` is a named part of a test. Later steps can use the names made in it.
The first that fails ends the test.

**Checks.** In any test, each line that gives a `Bool` must be true. A test needs at least one.

**Shared setup** is a function, `test fn`, which only tests can call and which can make mocks and hold steps.

## Running the whole program

`main.start(...)` runs the real `main` and gives a `Program`. An access that is not given is an empty mock,
as in a `typing` test. Steps and typed lines that a given mock holds are done first, one after another.

| Code | Does |
|---|---|
| `shop.do(step)` | One step, as in a `doing` test: `Press`, `Type`, `Enter`, `Back`. Also `Say("add Milk")`, a line typed in the terminal, and `Wait(5.minutes)` |
| `shop.shows("Paid")`, `shop.read()` | Whether that line is on the screen; every line |
| `shop.ask(request)` | Sends a request to a program that serves, and gives its `Answer` |
| `shop.close()` | Closes the screen, ends what is typed, and stops a program that still runs. Starting `main` again with the same `system.Files` shows what was kept |
| `shop.ended()` | An `Option<Ran>`: the exit code, what was printed, and the words on standard error |

After each call the program runs until it can go no further, with tasks and mock time as in
[together](../together/together-design.md) and [screens](../screens/screens-design.md), so its result is always the same.

## Four things to mock

| What | How | Held to |
|---|---|---|
| The machine: files, clock, chance, network | `system.Files.mock(...)` and the others ([outside](../outside/outside-design.md)) | Lidra's own library |
| A remote service | `mock Bank at "https://..."` | A recording of the real one |
| A library in another language | `mock Post for js "nodemailer"` | Its typings file |
| A function of the program | `swap price_today with fn(...) { ... } "why"` | The function's first line |

### A remote service

```
export mock Bank at "https://bank.example.com" like "bank" {
  state paid: List<Payment> = []

  action answer(request: Request) -> Answer {
    const asked: Payment = Json.read(request.body.to_text())
    const known = paid.any(fn(old) { old.order == asked.order })
    if not known { paid = paid.add(asked) }
    Answer.text("paid")
  }
}
```

It is a small server, written as an app is. A test reads `bank.paid` but cannot
set it. An error in an action fails the test, since the program sent something the service would not
understand. `Bank()` makes an access: everything that holds it sees the same one.

`bank.becomes(...)` sets how it behaves from then on:

| `Trouble` | The service |
|---|---|
| `Fine` | Works |
| `Slow(by: 30.seconds)` | Works, and answers late |
| `Broken` | Answers with status 500 and does nothing |
| `Down` | Cannot be reached |
| `Silent` | Never answers and does nothing |
| `AnswerLost` | Does the work, and the answer never arrives |

`for any trouble: Trouble` tries them all, with `Slow` by 1 second, 30 seconds and 5 minutes. In a
[trial](../../trials/testing/README.md), a shop with a planted mistake took the money twice only under `AnswerLost`, or `Slow` past its patience.

**Recordings.** `Recording(name: "bank", at: "https://sandbox.example.com", keys: ["BANK_KEY"])` is a service too.
`lidra record shop.lid bank` runs the tests that use it against the real address, and keeps what was said in
`recordings/bank.json`. No other command reaches a real service. In every other run it answers from that file, and a request it does not hold fails the test.

`{BANK_KEY}` in a request becomes the environment variable's value only as the request leaves, and is put back
before anything is written. Cookies and `authorization` headers are never written.

`like "bank"` holds a mock to a recording. `lidra check` asks a new `Bank` each recorded request, in
order, and compares status and the fields and kinds of value in the answer, not the values.

A test holds what its recording holds, so it runs again when that changes.

### A library

A library that only computes is called for real. One that sends something needs a mock:

```
import Mail, Transporter from js "nodemailer"

mock Post for js "nodemailer" {
  state sent: List<Mail> = []

  action Transporter.send_mail(mail: Mail) { sent = sent.add(mail) }
}
```

`swap js "nodemailer" with post` puts it in place for the rest of the test. The checker compares each function with the
library's typings. Where the typings say `Any`, the mock may give any type or nothing.
A held value, such as a `Transporter`, needs no code: the mock makes one. An action that calls a function it was
given ends the test if that fails. `becomes` works here too: `Broken` is an error, `Down` a crash.
A test starts a library's engine only when it calls the real library.

**Nothing real by accident.** If a test can reach a library whose `access` includes the network, the test must swap it,
or the import must say `test real "why"`. Otherwise the checker rejects it.

### A function of the program

```
swap price_today with fn(_) { 4.50 } "The real price changes every day."
```

The last choice, after handing in a function or a record of functions ([data](../data/data-design.md)). It holds for the
rest of the test. The new function takes and gives the same, errors included.

**A test cannot swap what it proves.** `test paid_once` may not swap a function that `keeps paid_once`, nor swap
a library to prove a rule of its import.

## When a long test fails

```
shop.tests.lid:18:5: test failed
  test paid_once, with trouble = AnswerLost
    ok       the bank has a bad day, and Ann presses Pay
    failed   the bank is well again, and Ann presses Pay if it is there
      bank.paid.count == 1
        gave 2, expected 1
  the screen showed: Tea, 4.50 | Thank you!
  Bank was asked:
    POST /payments  order A-100-1  took it, answer lost
    POST /payments  order A-100-2  200
  rule paid_once: However often Pay is pressed, the bank takes the money once.
```

## What is listed

`lidra intent` shows, beside each rule, the mocks and swaps its tests lean on. A service
with no recording is marked `from memory`, and a recording has its date.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Word for a stand-in | `mock` | `fake` | It is the word most people and models already use, though strictly a mock only checks how it was called |
| Checks | Every true-or-false line | `assert`, `expect(...).to_be(...)` | A second vocabulary to learn, for what a line already says |
| Where long tests live | A file named for its program | Beside the code; a folder of tests | Fifty lines hide the code; a folder loses the link |
| Checking calls | Read the mock's state | "Was called twice with..." | That proves how, not what came of it |
| A library that can reach the network | Mocked, unless the import gives a reason | Called for real | A test could send or charge something |
| Trouble | A type with cases | Written by hand in each mock | `for any` can then try every one |
| Swapping own functions | Allowed, with a reason and a limit | Not at all | The owner asked for it, and some code cannot be reached otherwise |

## Open Questions & Future Decisions

### Deferred
1. A mock service on an open line (WebSocket) that answers what it is sent.

## References

- R1: https://arxiv.org/abs/2602.00409
