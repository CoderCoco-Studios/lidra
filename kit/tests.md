# Long tests, mocks and coverage

Short tests stand beside the code. Long ones, and everything that stands in for the world
outside, live in a second file. `lidra check` finds it by its name.

File `kettle.lid`:

```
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
  const request = Request.to(address: maker_address, method: "POST", body)
  match clock.within(
    limit: 10.seconds,
    do: fn() { try net.ask(request) },
  ) {
    answer => if answer.status != 200 { fail NoAnswer }
    TooSlow => fail NoAnswer
    NetworkError => fail NoAnswer
  }
}

fn run(terminal: system.Terminal, net: system.Network, clock: system.Clock) fails NoAnswer {
  try send(net, clock, order: Order(id: "A-1", count: 1))
  terminal.print("Ordered.")
}

fn main(terminal: system.Terminal, net: system.Network, clock: system.Clock) exits 1 {
  match run(terminal, net, clock) {
    NoAnswer as problem => system.exit(1, saying: problem.message)
  }
}
```

File `kettle.tests.lid`:

```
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
    Some(ran) => ran.code == 1
    None => false
  }
}
```

- **Every line that gives a `Bool`** in a test must be true. `step` names a part, for the message.
- **`main.start(...)`** runs the real `main`, in a `.tests.lid` file only. Then `.do(Press("Pay"))`,
  `.do(Say("add Milk"))`, `.shows("Paid")`, `.read()`, `.ask(request)`, `.ended()` and `.close()`.
- **A service** is `mock Name at "https://..."`. `for any trouble: Trouble` tries `Fine`,
  `Slow`, `Broken`, `Down`, `Silent` and `AnswerLost`.
- **What the real service says** is kept by `lidra record file.lid bank`, for a
  `Recording(name: "bank", at: "https://...", keys: ["BANK_KEY"])`. `mock Bank at "..." like "bank"`
  holds a mock to it.
- **A library**: `mock Post for js "nodemailer" { ... }`, then `swap js "nodemailer" with Post()`.
- **A function of the program**: `swap price_today with fn(_) { 4.50 } "The real one changes."`
  It is the last choice, and never for code that keeps the rule being tested.
- **Data**: `Order.mock(id: "A-1")` fills in the other fields.
- **Long results**: `receipt(order) == saved("receipt")`, written by `--save receipt`. Read it first.
- **Setup** that tests share is a `test fn`. **Speed** is `speed "a year" { totals(year) }`, timed by
  `lidra speed`. `test skipped "why" { ... }` does not run, and proves nothing.
- **Tasks** run in up to 100 orders in every test. A failure says which: repeat it with `--order 5`.
  `lidra test file.lid --race` tries many more, and watches C libraries.
- **WebAssembly**: `lidra test file.lid --wasm` runs them there too, and lists what differs.

## Whether the tests are enough

A rule counts as proved only when a test named for it runs the code that `keeps` it.

    lidra cover file.lid            what no test runs, code that keeps a rule first
    lidra cover file.lid --changed  only what differs from the main branch
    lidra cover file.lid --break    breaks one line at a time, and lists each break that
                                      no test notices. Do this before you say you are done

Answer a break with a test that would fail on it. Never write one that only runs the line.
Code that no test can run says so under its first line: `untested "Only a person can hear it."`
