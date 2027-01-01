---
title: Recordings and saved results
summary: How to record what a real service says and replay it in tests, hold a mock to that recording, and compare long results with a saved file.
---

Two things in a test are often wrong when written from memory: what a remote service
answers, and what a long result should look like. Lidra keeps both in files that are made
from the real thing, that belong in version control, and that only one deliberate command
can write.

- A *recording* holds the requests and answers of a real service: `recordings/bank.json`.
- A *saved result* holds a text that a function gave: `saved/receipt.txt`.

## Recording a real service

A mock written from memory can be wrong, and a wrong mock hides a broken program. A
`Recording` is a service whose answers are those the real service gave.

The program below asks a bank for a balance and pays from it. So that you can repeat every
step, the bank here is a small server on the same machine, at `http://127.0.0.1:8765`. In
your program it is the address of the service's sandbox.

```lidra
module Wallet "Show what is in the bank, and pay from it."
  rule tells_truth "The balance shown is the one the bank gives."

type Balance {
  owner: Text
  amount: Int
}

type Payment {
  amount: Int
}

const bank = "http://127.0.0.1:8765"

fn balance(net: system.Network, key: Text) -> Int
  fails NetworkError, NotText, BadJson
  keeps tells_truth
{
  const asked = Request.to(
    address: "{bank}/balance?of=ann",
    headers: ["x-key": key],
  )
  const answer = try net.ask(asked)
  const read: Balance = try Json.read(answer.body.to_text())
  read.amount
}

fn pay(net: system.Network, amount: Int) -> Int fails NetworkError {
  const asked = Request.to(
    address: "{bank}/payments",
    method: "POST",
    body: Json.write(Payment(amount)).bytes,
  )
  const answer = try net.ask(asked)
  answer.status
}

fn run(
  terminal: system.Terminal,
  net: system.Network,
  settings: system.Settings,
)
  fails NetworkError, NotText, BadJson
{
  const key = settings.variable("BANK_KEY") else ""
  terminal.print("{try balance(net, key)}")
}

fn main(
  terminal: system.Terminal,
  net: system.Network,
  settings: system.Settings,
)
  exits 1
{
  match run(terminal, net, settings) {
    NetworkError | NotText | BadJson as problem => system.exit(
      1,
      saying: problem.message,
    )
  }
}
```

The test, in `wallet.tests.lid`, makes a `Recording` and puts it on a mock network as it
would a [mock service](mocks.md):

```lidra
tests for Wallet

test tells_truth {
  const real = Recording(
    name: "bank",
    at: "http://127.0.0.1:8765",
    keys: ["BANK_KEY"],
  )
  const net = system.Network.mock(services: [real])
  balance(net, key: "\{BANK_KEY\}") == 10
  pay(net, amount: 3) == 200
  balance(net, key: "\{BANK_KEY\}") == 7
}
```

| Argument | Meaning |
| --- | --- |
| `name` | The recording's name, which names its file: `recordings/bank.json` beside the program. Small letters, digits, `_` and `-`, written out as a plain text |
| `at` | The address of the real service. The recording answers requests under it |
| `keys` | Names of environment variables that hold secrets. Optional |

### Before anything is recorded

A recording answers only from its file. With no file yet, the test fails and gives the
command that makes one:

```console
$ lidra check wallet.lid
wallet.tests.lid:3:1: this test stopped before it finished
  test tells_truth {
  ^
  core.lid:527:3: the recording bank does not hold GET /balance?of=ann
try: lidra record wallet.lid bank
  bank was asked:
    GET /balance  failed
  rule tells_truth: The balance shown is the one the bank gives.
  module Wallet: Show what is in the bank, and pay from it.
```

Nothing was sent to the bank. `lidra check`, `lidra test` and `lidra run` never reach a
real service from a test.

### Recording

`lidra record <file> <name>` runs the tests that use the recording of that name, this time
against the real address, and writes each request and answer in order:

```console
$ BANK_KEY=s3cr3t lidra record wallet.lid bank
Recorded 3 requests of 1 test in recordings/bank.json
```

A test that fails against the real service is reported as any failing test is, and the
command ends with exit status 1. When a test stops before it finishes, as it does when a key
is missing, no file is written.

From then on, every other command answers from the file:

```console
$ lidra check wallet.lid
OK: 1 module, 3 functions, 1 test (1 run)
native: yes. page: no, it has no Screen. wasm: no, it reaches the network (wallet.lid:51).
```

The real bank can be switched off, and the test still passes, quickly and with the same
result each time.

1. Write the test with a `Recording`.
2. Run `lidra record` once, where the real service and its keys are available.
3. Commit `recordings/bank.json`.
4. Record again when the service changes, or when the test asks something new.

`lidra record` is the only command that reaches a real service from a test.

### What the file holds

```json
{"name":"bank","recorded":"2026-12-30","asked":[
{"method":"GET","path":"/balance?of=ann","headers":{"x-key":"{BANK_KEY}"},"body":"","status":200,"gave":{"server":"BaseHTTP/0.6 Python/3.13.18","date":"Wed, 30 Dec 2026 00:40:23 GMT","content-type":"application/json","content-length":"30"},"answer":"{\"owner\": \"ann\", \"amount\": 10}"},
{"method":"POST","path":"/payments","headers":{},"body":"{\"amount\":3}","status":200,"gave":{"server":"BaseHTTP/0.6 Python/3.13.18","date":"Wed, 30 Dec 2026 00:40:23 GMT","content-type":"application/json","content-length":"12"},"answer":"{\"taken\": 3}"},
{"method":"GET","path":"/balance?of=ann","headers":{"x-key":"{BANK_KEY}"},"body":"","status":200,"gave":{"server":"BaseHTTP/0.6 Python/3.13.18","date":"Wed, 30 Dec 2026 00:40:23 GMT","content-type":"application/json","content-length":"29"},"answer":"{\"owner\": \"ann\", \"amount\": 7}"}
]}
```

The file has the day it was recorded and one line for each request with its answer. The
recording answers in the order it was told: the same `GET` gives 10 the first time and 7
after the payment, as the real bank did.

A request that the file does not hold fails the test. Here the test pays 5 where the
recording paid 3:

```console
$ lidra check wallet.lid
wallet.tests.lid:3:1: this test stopped before it finished
  test tells_truth {
  ^
  core.lid:527:3: the recording bank does not hold POST /payments  {"amount":5}
try: lidra record wallet.lid bank
  bank was asked:
    GET /balance  200
    POST /payments  {"amount":5}  failed
  rule tells_truth: The balance shown is the one the bank gives.
  module Wallet: Show what is in the bank, and pay from it.
```

A recording is part of each test that uses it. When the file changes, those tests run
again. See [which tests a command runs](overview.md#which-tests-a-command-runs).

### Secrets stay out of the file

A real service usually wants a key. The key must reach the service while recording, and
must never be written down.

- List the environment variable's name in `keys`: `keys: ["BANK_KEY"]`.
- In the test, write the name in braces where the key goes: `"\{BANK_KEY\}"`. The
  backslashes make the braces plain text, so the test's text is `{BANK_KEY}` and holds no
  secret.
- As a request leaves during `lidra record`, `{BANK_KEY}` becomes the variable's value.
  Before anything is written, the value is put back to its name wherever it appears, in
  the request and in the answer.

The file above shows `"x-key":"{BANK_KEY}"`, not the key. The stand-in bank also sent a
`Set-Cookie` header, which is not in the file: cookies and `authorization` headers are
never written.

`lidra record` refuses to run without the variable:

```console
$ lidra record wallet.lid bank
wallet.tests.lid:3:1: this test stopped before it finished
  test tells_truth {
  ^
  core.lid:537:43: BANK_KEY is not set, and this recording needs it. Set it only where lidra record runs.
  bank was asked:
    GET /balance  failed
  rule tells_truth: The balance shown is the one the bank gives.
  module Wallet: Show what is in the bank, and pay from it.
```

Runs that answer from the file do not need the variable.

:::warning
A recording keeps whatever else the service answers: names, balances, addresses. Record
against a sandbox or a test account, and read the file before you commit it.
:::

### Naming a recording that is not used

```console
$ lidra record wallet.lid cash
no test of wallet.lid uses a recording called cash. They use: bank.
```

## Holding a mock to a recording

A recording replays one conversation. A [mock service](mocks.md) can answer any
conversation, which tests with [trouble](mocks.md#trouble) need, and it can be wrong.
`like` ties the two: it holds a mock to a recording.

```lidra
mock Bank at "http://127.0.0.1:8765" like "bank" {
  state taken: Int = 0

  action answer(request: Request) -> Answer {
    if request.method == "POST" {
      const asked: Payment = Json.read(request.body.to_text())
      taken += asked.amount
      return Answer.text(
        Json.write(Taken(taken: asked.amount)),
        kind: "application/json",
      )
    }
    Answer.text(
      Json.write(Balance(owner: "ann", amount: 10 - taken)),
      kind: "application/json",
    )
  }
}

type Taken {
  taken: Int
}

test {
  const mock = Bank()
  const net = system.Network.mock(services: [mock])
  pay(net, amount: 4) == 200
  balance(net, key: "any") == 6
  mock.taken == 4
}
```

At every check, Lidra makes a new `Bank`, asks it each recorded request in order, and
compares the mock's answer with the recorded one: the status, and the fields and kinds of
value in the answer. It does not compare the values themselves, so the mock is free to
compute its own balances.

If the mock's `GET` answer lacks the `owner` field that the real bank sends:

```console
$ lidra check wallet.lid
wallet.tests.lid:15:43: core.lid:613:64: Bank is not like the recording bank: in the answer to GET /balance?of=ann, owner is there, and Bank gives none
  mock Bank at "http://127.0.0.1:8765" like "bank" {
                                            ^
  module Wallet: Show what is in the bank, and pay from it.
```

`lidra intent` shows what each rule's tests lean on. A recording has its date, and a mock
held to none is marked `from memory`:

```console
$ lidra intent wallet.lid
module Wallet: Show what is in the bank, and pay from it.
  rule tells_truth: The balance shown is the one the bank gives.
    kept by fn balance
    proved by the test on line 3 of wallet.tests.lid
      with the recording bank of 2026-12-30
```

:::why
Agents write many mocks, and a mock is a claim about someone else's system. A recording
turns the claim into evidence with a date on it, and `like` keeps every later edit of the
mock honest against that evidence.
:::

## Saved results

Some results are long: a receipt, a report, a page of text. Writing the expected text into
the test by hand is slow, and hard to read. `saved("name")` gives the text of
`saved/name.txt` beside the program, to compare with `==`:

```lidra
module Receipt "Print a receipt that a buyer can check line by line."
  rule shows_total "The last line is the total of the lines above it."

type Line {
  name: Text
  cents: Int
}

fn money(cents: Int) -> Text {
  const part = cents.remainder(100)
  const pad = if part < 10 { "0" } else { "" }
  "{cents.quotient(100)}.{pad}{part}"
}

fn receipt(lines: List<Line>) -> Text
  keeps shows_total
{
  var text = "RECEIPT\n"
  var total = 0
  for line in lines {
    text = "{text}{line.name}  {money(line.cents)}\n"
    total += line.cents
  }
  "{text}TOTAL  {money(total)}"
}

const sample = [Line(name: "Tea", cents: 450), Line(name: "Scone", cents: 305)]

test shows_total: receipt(sample) == saved("receipt")

fn main(terminal: system.Terminal) { terminal.print(receipt(sample)) }
```

### Writing a saved result

With no file yet, the test fails and gives the command that writes one:

```console
$ lidra check receipt.lid
receipt.lid:29:1: this test stopped before it finished
  test shows_total: receipt(sample) == saved("receipt")
  ^
  core.lid:590:18: there is no saved result called receipt
try: lidra test receipt.lid --save receipt
  rule shows_total: The last line is the total of the lines above it.
  module Receipt: Print a receipt that a buyer can check line by line.
```

```console
$ lidra test receipt.lid --save receipt
Saved 4 lines in saved/receipt.txt
```

```text
RECEIPT
Tea  4.50
Scone  3.05
TOTAL  7.55
```

Read the file before you rely on it. `--save` writes what the code gives, right or wrong.
The saved text is the claim, and the first reading is the only time anyone checks it
against intent. Then commit it, so that a later change shows up in review.

### When the result changes

After that, the test compares. When the texts differ, the message shows the lines that do:

```console
$ lidra check receipt.lid
receipt.lid:29:1: test failed
  test shows_total: receipt(sample) == saved("receipt")
  ^
  receipt is not as it was saved:
    line 4  - TOTAL  7.55
    line 4  + SUM  7.55
  if it should be: lidra test receipt.lid --save receipt
  rule shows_total: The last line is the total of the lines above it.
  module Receipt: Print a receipt that a buyer can check line by line.
```

Either the code is wrong and you fix it, or the new text is right and you save it again by
name.

`--save` takes one name, and there is no form that saves every result at once. Only
`lidra test` takes it, and the name must be one that a test uses:

```console
$ lidra test receipt.lid --save other
no test of receipt.lid uses a saved result called other.
```

:::why
Tools that accept every changed snapshot at once invite one keystroke that makes all tests
pass, whatever broke. An agent that accepts everything has tested nothing. Naming one
result means looking at one result.
:::

A saved result is part of each test that uses it, so those tests run again when the file
changes.

## Files and commands

| File | Written by | Read by |
| --- | --- | --- |
| `recordings/<name>.json` | `lidra record file.lid name` | Every test that makes `Recording(name: "<name>", ...)`, and each `mock ... like "<name>"` |
| `saved/<name>.txt` | `lidra test file.lid --save name` | Every test that calls `saved("<name>")` |

Both folders stand beside the program and belong in version control.

## See also

- Next: [Tests with made-up values](property-tests.md)
- [Mocks](mocks.md)
- [Stand-ins for files, clock and network](stand-ins.md)
- [lidra speed and lidra record](../tool/speed-record.md)
- [lidra test](../tool/test.md), for `--save`
- [lidra intent](../tool/intent.md)
