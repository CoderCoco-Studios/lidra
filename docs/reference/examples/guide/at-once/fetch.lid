module Fetch "Load a customer's page from two services at once."
  rule never_stuck "A page is never waited on for more than five seconds."
  rule first_error "When both services fail, the error is the customer service's."

type Page {
  customer: Text
  orders: Text
}

fn load(net: system.Network, id: Int) -> Page fails NetworkError
  keeps first_error
{
  together {
    const customer = try net.get("https://shop.example/customers/{id}")
    const orders = try net.get("https://shop.example/orders/{id}")
  }
  Page(customer, orders)
}
test {
  const net = system.Network.mock([
    "https://shop.example/customers/7": "Ann",
    "https://shop.example/orders/7": "2 teas",
  ])
  load(net, id: 7) == Page(customer: "Ann", orders: "2 teas")
}
test first_error {
  match load(net: system.Network.mock([:]), id: 7) {
    _ => false
    NetworkError(address) => address == "https://shop.example/customers/7"
  }
}

fn load_soon(net: system.Network, clock: system.Clock, id: Int) -> Page
  fails NetworkError, TooSlow
  keeps never_stuck
{
  try clock.within(
    limit: 5.seconds,
    do: fn() { try load(net, id) },
  )
}
test never_stuck {
  const net = system.Network.mock(
    ["https://shop.example/customers/7": "Ann"],
    never_answers: ["https://shop.example/orders/7"],
  )
  const clock = system.Clock.mock()
  match load_soon(net, clock, id: 7) {
    _ => false
    NetworkError => false
    TooSlow => true
  }
}

fn run(terminal: system.Terminal, net: system.Network, clock: system.Clock)
  fails NetworkError, TooSlow
{
  const page = try load_soon(net, clock, id: 7)
  terminal.print("{page.customer}: {page.orders}")
}

fn main(terminal: system.Terminal, net: system.Network, clock: system.Clock)
  exits 1
{
  match run(terminal, net, clock) {
    NetworkError | TooSlow as problem => system.exit(1, saying: problem.message)
  }
}
