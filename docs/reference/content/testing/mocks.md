---
title: Mocks
summary: How to write a mock of a remote service or of a library in another language, give it trouble, swap a function of your own, and keep tests from reaching anything real.
---

A *mock* stands in for something a program talks to, so that a test reaches nothing real.
Lidra has four kinds, for four kinds of thing:

| What | How | Held to |
| --- | --- | --- |
| The machine: files, clock, chance, network | `system.Files.mock(...)` and the others, on [Stand-ins](stand-ins.md) | Lidra's own library |
| A remote service | `mock Bank at "https://..." { ... }` | A [recording](recordings.md) of the real one |
| A library in another language | `mock Post for js "postbox" { ... }` | The library's typings file |
| A function of the program | `swap price_today with fn() { ... } "why"` | The function's first line |

A wrong mock hides a broken program, because the test passes against something the real
world does not do. Three ideas run through this page to keep that from happening:

1. **Mock at the edge.** Mock the service, not the function that calls it. The more of the
   real program a test runs, the more it proves.
2. **A mock is held to the real thing** wherever that can be checked: the last column
   above.
3. **Every mock is listed.** `lidra intent` shows, beside each rule, what its tests lean
   on.

Mocks and swaps are written only in a [tests file](tests-files.md).

## A remote service

A mock service is a small server that remembers. It is written as an
[app](../guide/apps.md) is: `state`, and an action named `answer` that takes a `Request`
and gives an `Answer`.

The program orders a kettle from its maker over HTTP. This is `kettle.lid`:

```lidra
module Kettle "Order a kettle from the maker."
  rule once "However often an order is sent, one kettle comes."
  rule says_so "When the maker does not answer, the buyer is told."

error NoAnswer "The maker did not answer. Try again later."

type Order {
  id: Text
  count: Int
}

const maker_address = "https://maker.example.com"

fn send(net: system.Network, clock: system.Clock, order: Order) fails NoAnswer
  keeps once, says_so
{
  const body = Json.write(order).bytes
  const request = Request.to(
    address: "{maker_address}/orders",
    method: "POST",
    body,
  )
  match clock.within(
    limit: 10.seconds,
    do: fn() { try net.ask(request) },
  ) {
    answer => if answer.status != 200 { fail NoAnswer }
    TooSlow => fail NoAnswer
    NetworkError => fail NoAnswer
  }
}

fn run(terminal: system.Terminal, net: system.Network, clock: system.Clock)
  fails NoAnswer
{
  try send(net, clock, order: Order(id: "A-1", count: 1))
  terminal.print("Ordered.")
}

fn main(terminal: system.Terminal, net: system.Network, clock: system.Clock)
  exits 1
{
  match run(terminal, net, clock) {
    NoAnswer as problem => system.exit(1, saying: problem.message)
  }
}
```

And this is `kettle.tests.lid`:

```lidra
tests for Kettle

mock Maker at "https://maker.example.com" {
  state orders: List<Order> = []

  action answer(request: Request) -> Answer {
    const order: Order = Json.read(request.body.to_text())
    const known = orders.any(fn(old) { old.id == order.id })
    if not known { orders = orders.add(order) }
    Answer.text("ok")
  }
}

test {
  const maker = Maker()
  const net = system.Network.mock(services: [maker])
  send(net, clock: system.Clock.mock(), order: Order(id: "A-1", count: 2))
  maker.orders == [Order(id: "A-1", count: 2)]
}

test once: for any trouble: Trouble {
  const maker = Maker()
  const net = system.Network.mock(services: [maker])
  const clock = system.Clock.mock()
  const order = Order.mock(id: "A-1")

  step "the maker has a bad day" {
    maker.becomes(trouble)
    match send(net, clock, order) {
      NoAnswer => {}
    }
    maker.orders.count <= 1
  }
  step "the maker is well, and the order is sent again" {
    maker.becomes(Fine)
    send(net, clock, order)
    maker.orders.count == 1
  }
}

test says_so {
  const maker = Maker()
  maker.becomes(Down)
  const program = main.start(net: system.Network.mock(services: [maker]))
  match program.ended() {
    Some(ran) => ran.code == 1 and ran.complained == "The maker did not answer. Try again later."
    None => false
  }
}
```

```console
$ lidra check kettle.lid
OK: 1 module, 4 functions, 3 tests (3 run)
native: yes. page: no, it has no Screen. wasm: no, it reaches the network.
```

The parts:

- **`mock Maker at "https://maker.example.com"`** declares the mock and the address it
  answers under. The address starts with `https://` or `http://`. The mock answers every
  request to that address and to paths below it, and to no other host.
- **`Maker()`** makes one. Each call makes a fresh mock with its starting state. Everything
  that holds the same one sees the same state.
- **`system.Network.mock(services: [maker])`** puts it on a mock network. The program is handed
  that network and never knows the difference.
- **`maker.orders`** reads the mock's state from the test. This is how a test checks what
  came of the program's requests.

### Read the state, do not count the calls

The first test checks `maker.orders`, which is what the maker ended up with. It does not
check that `send` made one request with a certain body. Reading the state proves what came
of the calls, not how they were made, and it keeps passing when the program is rewritten to
do the same thing another way.

A test can read a mock's state and cannot set it. Only the mock's own actions change it:

```console
$ lidra check kettle.lid
kettle.tests.lid:15:3: only an action of Maker changes orders
    maker.orders = []
    ^
  module Kettle: Order a kettle from the maker.
```

### An error in a mock fails the test

The `answer` action needs no `try` and lists no errors. If it fails, the program sent
something the service would not understand, and that fails the test. Here a test sends a
`GET` with no body to a mock that reads JSON:

```console
$ lidra check kettle.lid
kettle.tests.lid:13:1: test failed
  test {
  ^
  Json.read(request.body.to_text()) gave back BadJson: the top: the text ends too soon
  Maker was asked:
    GET /orders  failed
  module Kettle: Order a kettle from the maker.
```

The checker requires the shape of a service:

```console
$ lidra check kettle.lid
kettle.tests.lid:3:6: Maker needs action answer(request: Request) -> Answer
  mock Maker at "maker.example.com" {
       ^
  module Kettle: Order a kettle from the maker.
kettle.tests.lid:3:15: a service's address starts with https:// or http://
  mock Maker at "maker.example.com" {
                ^
  module Kettle: Order a kettle from the maker.
```

## Trouble

Real services have bad days. `mock.becomes(trouble)` sets how a mock behaves from then on.
`Trouble` is a choice type of the standard library:

| `Trouble` | The service |
| --- | --- |
| `Fine` | Works |
| `Slow(by: 30.seconds)` | Works, and answers that much later on the mock clock |
| `Broken` | Answers with status 500, and does nothing |
| `Down` | Cannot be reached |
| `Silent` | Never answers, and does nothing |
| `AnswerLost` | Does the work, and the answer never arrives |

`AnswerLost` is the one that finds the most mistakes. The service took the order, the
program never heard, and a program that sends the order again under a new number orders
twice.

Because `Trouble` is a type, [`for any`](property-tests.md) can try every case:
`test once: for any trouble: Trouble { ... }` above runs once for each trouble, with `Slow`
by 1 second, 30 seconds and 5 minutes. The test's shape is the one to copy for any service
that must do something once:

1. The service has a bad day, and the program tries. Whatever happens, the work is done at
   most once.
2. The service is well again, and the program tries again. Now the work is done exactly
   once.

The first step matches on `NoAnswer`, because under most troubles `send` fails, and a test
fails on an error it did not match. Under `Fine` the call succeeds and the match has
nothing to do.

### What a failure shows

Plant a mistake: `send` stamps each order's `id` with the time, so a second try looks like
a new order.

```console
$ lidra check kettle.lid
kettle.tests.lid:37:5: test failed
      maker.orders.count == 1
      ^
  with trouble = Slow(1)
  ok        the maker has a bad day
  failed    the maker is well, and the order is sent again
    maker.orders.count gave 2
    expected 1
    Maker was asked:
      POST /orders  {"id":"A-1-946728000","count":1}  200, after 1 seconds
      POST /orders  {"id":"A-1-946728001","count":1}  200
  rule once: However often an order is sent, one kettle comes.
  module Kettle: Order a kettle from the maker.
```

The message gives the trouble that failed, the steps, the check, and every request the mock
was asked with what it answered. When a test started `main`, it also shows what was on the
screen or last printed. An agent or a person can see from the two request bodies what went
wrong without running anything.

## A library in another language

A library that only computes is called for real in tests. A library that sends something,
such as mail, needs a mock. The program below imports a JavaScript library named `postbox`
and gives it access to the network. (How a library is added, and its typings file, are on
[Using libraries from other languages](../interop/overview.md) and
[The project file](../packages/project-file.md).)

```lidra
module Receipts "A person who paid can prove it."
  rule one_each "Each payment gets one receipt."
  rule owns_up "When the post is down, the buyer is told that no receipt was sent."

import Mail, connect from js "postbox"
  access Network

fn price_today() -> Decimal { 4.50 }

fn receipt(who: Text) -> Text fails JSError
  keeps one_each
{
  const post = try connect("post.example.com")
  try post.send_mail(Mail(address: who, about: "Tea, {price_today()}"))
  const count = try post.count()
  "{count} sent"
}

fn told(who: Text) -> Text
  keeps owns_up
{
  match receipt(who) {
    said => said
    JSError => "No receipt was sent. Ask at the counter."
  }
}

fn main(terminal: system.Terminal) { terminal.print(told("ann@example.com")) }
```

The library's typings file says what it offers:

```lidra
typings for js "postbox"

type Transporter

type Mail {
  address: Text
  about: Text
}

fn connect(host: Text) -> Transporter

fn Transporter.send_mail(mail: Mail)
fn Transporter.count() -> Int
```

The mock names the library, and has one action for each function the program calls:

```lidra
tests for Receipts

mock Post for js "postbox" {
  state sent: List<Mail> = []

  action Transporter.send_mail(mail: Mail) { sent = sent.add(mail) }
  action Transporter.count() -> Int { sent.count }
}

test one_each {
  const post = Post()
  swap js "postbox" with post
  receipt("ann@example.com") == "1 sent"
  post.sent == [Mail(address: "ann@example.com", about: "Tea, 4.5")]
}

test owns_up {
  const post = Post()
  swap js "postbox" with post
  post.becomes(Broken)
  told("ann@example.com") == "No receipt was sent. Ask at the counter."
  post.sent == []
}
```

- **`mock Post for js "postbox"`** declares a mock of that library. The language word and
  the name are those of the import.
- **`action Transporter.send_mail(...)`** stands in for a function of the library's type
  `Transporter`. A function that belongs to no type is written `action name(...)`.
- **`swap js "postbox" with post`** puts the mock in the library's place for the rest of
  the test.
- A value the library holds, such as the `Transporter` that `connect` gives, needs no code.
  The mock makes one.
- **`post.becomes(Broken)`** works here too: each call then fails with the library's error,
  `JSError` for JavaScript.

### Held to the typings

The checker compares each action with the library's typings. An action with another shape
is refused, so a mock cannot drift from the library it stands for:

```console
$ lidra check receipts.lid
receipts.tests.lid:7:22: Transporter.count is not as postbox has it
    action Transporter.count() -> Text { "1" }
                       ^
  its shape: fn Transporter.count() -> Int
  module Receipts: A person who paid can prove it.
```

A mock needs only the actions that its tests reach. If the program calls a function that
the mock lacks, the test fails and names it.

### Nothing real by accident

If a test can reach a library whose import gives it access to the network, the test must
swap that library. Otherwise the checker refuses the test:

```console
$ lidra check receipts.lid
receipts.tests.lid:10:1: this test can reach postbox, which may reach the network
  test one_each: receipt("ann@example.com") == "1 sent"
  ^
  try: swap js "postbox" with a mock of it, or test real "why" under its import
  module Receipts: A person who paid can prove it.
```

When calling the real library in tests is safe, say why under its import, with `test
real`:

```lidra
import Mail, connect from js "postbox"
  access Network
  test real "This copy of postbox only counts, and sends nothing."
```

Tests of that file may then call the library without a swap.

:::why
A test that reaches a real mail service sends mail, and one that reaches a payment service
charges a card. An agent writing a test cannot be expected to know which imports are
dangerous, so the checker decides from the access the import asks for, and a person signs
the exception with a reason.
:::

## A function of the program

`swap` also replaces one function of the program for the rest of a test. It takes the
function's name, the function to use instead and a reason in quotes:

```lidra
test one_each {
  const post = Post()
  swap js "postbox" with post
  swap price_today with fn() { 3.00 } "The real price changes every day."
  told("ann@example.com") == "1 sent"
  post.sent.map(fn(mail) { mail.about }) == ["Tea, 3"]
}
```

The new function must take and give what the swapped one does, errors included. The reason
is required:

```console
$ lidra check receipts.lid
receipts.tests.lid:28:38: expected the reason in quotes, but found the end of the line
    swap price_today with fn() { 3.00 }
                                       ^
  module Receipts: A person who paid can prove it.
```

This is the last choice. Before swapping a function, consider handing the code a stand-in
or a mock service, or passing the function in as a parameter. A swap replaces part of the
program you mean to test.

A swap of a function comes too late for a `const` at the top of a file that calls it, since
such a `const` is worked out before any test starts. The tool says so.

### A test cannot swap what it proves

A test named for a rule may not swap a function that keeps that rule, nor swap a library to
prove a rule of its import. Otherwise the test would prove the stand-in:

```console
$ lidra check receipts.lid
receipts.tests.lid:28:8: told keeps owns_up, so a test of that rule cannot swap it
    swap told with fn(_) { "1 sent" } "Shorter."
         ^
  module Receipts: A person who paid can prove it.
```

## What is listed

`lidra intent` shows under each rule what its tests lean on: each mock, each swap with its
reason, and each recording with its date.

```console
$ lidra intent kettle.lid
module Kettle: Order a kettle from the maker.
  rule once: However often an order is sent, one kettle comes.
    kept by fn send
    proved by the test on line 21 of kettle.tests.lid
      with mock Maker at https://maker.example.com, from memory
  rule says_so: When the maker does not answer, the buyer is told.
    kept by fn send
    proved by the test on line 41 of kettle.tests.lid
      with mock Maker at https://maker.example.com, from memory
```

```console
$ lidra intent receipts.lid
module Receipts: A person who paid can prove it.
  rule one_each: Each payment gets one receipt.
    kept by fn receipt
    proved by the tests on lines 10 of receipts.tests.lid and 25 of receipts.tests.lid
      with mock Post for js "postbox"
      with price_today swapped: The real price changes every day.
...
```

`from memory` marks a mock service that is held to no recording: somebody wrote down what
they believe the service does. [Recordings](recordings.md) replace belief with what the
service said.

## Sharing a mock

Put `export` before `mock`, and the tests file of another program can import it:

```lidra
import Bank from tests Payments
```

See [Sharing between tests files](tests-files.md#sharing-between-tests-files).

:::planned
A mock service on a line that stays open, such as a WebSocket, which answers what it is
sent, is not in Lidra 0.2.0. For such a connection, `system.Network.mock` gives the lines of an
address's text as its messages: see [Network](../library/network.md).
:::

## See also

- Next: [Recordings and saved results](recordings.md)
- [Stand-ins for files, clock and network](stand-ins.md)
- [Tests files and long tests](tests-files.md)
- [Tests with made-up values](property-tests.md), for `for any trouble: Trouble`
- [Typings files](../interop/typings.md)
- [lidra intent](../tool/intent.md)
