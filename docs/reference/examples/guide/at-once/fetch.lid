goal Fetch "Load a customer's page from two services at once."
  rule never_stuck "A page is never waited on for more than five seconds."
  rule first_error "When both services fail, the error is the customer service's."

module Fetch for Fetch

type Page {
  customer: Text
  orders: Text
}

fn load(net: Network, id: Int) -> Page fails NetworkError
  keeps first_error
{
  together {
    const customer = try net.get("https://shop.example/customers/{id}")
    const orders = try net.get("https://shop.example/orders/{id}")
  }
  Page(customer, orders)
}
test {
  const net = Network.mock([
    "https://shop.example/customers/7": "Ann",
    "https://shop.example/orders/7": "2 teas",
  ])
  load(net, id: 7) == Page(customer: "Ann", orders: "2 teas")
}
test first_error {
  match load(net: Network.mock([:]), id: 7) {
    _ => false
    NetworkError(address) => address == "https://shop.example/customers/7"
  }
}

fn load_soon(net: Network, clock: Clock, id: Int) -> Page
  fails NetworkError, TooSlow
  keeps never_stuck
{
  try clock.within(
    limit: 5.seconds,
    do: fn() { try load(net, id) },
  )
}
test never_stuck {
  const net = Network.mock(
    ["https://shop.example/customers/7": "Ann"],
    never_answers: ["https://shop.example/orders/7"],
  )
  const clock = Clock.mock()
  match load_soon(net, clock, id: 7) {
    _ => false
    NetworkError => false
    TooSlow => true
  }
}

fn main(terminal: Terminal, net: Network, clock: Clock)
  fails NetworkError, TooSlow
{
  const page = try load_soon(net, clock, id: 7)
  terminal.print("{page.customer}: {page.orders}")
}
