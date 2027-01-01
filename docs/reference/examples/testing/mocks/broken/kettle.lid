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
  const stamped = order.copy(id: "{order.id}-{clock.now().value}")
  const body = Json.write(stamped).bytes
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
