goal Deliver "Tell a customer that the order is on its way."
  choice by_function "Sending is a function value. A Network in every function lost: tests would need a mock service."

module Deliver for Deliver

type Order {
  buyer: Text
  item: Text
}

fn by_email(net: Network) -> fn(Text) -> Text fails NetworkError {
  fn(body) { try net.post(address: "https://mail.example.com/send", body) }
}

fn deliver(send: fn(Text) -> Text fails NetworkError, order: Order) -> Text
  keeps by_function
{
  match send("{order.item} is on its way to {order.buyer}.") {
    _ => "Told {order.buyer}."
    NetworkError => "Could not reach {order.buyer}."
  }
}
test by_function {
  const order = Order(buyer: "Ann", item: "Tea")
  deliver(
    send: fn(_) { "ok" },
    order,
  ) == "Told Ann."
}

test {
  const net = Network.mock(["https://mail.example.com/send": "ok"])
  const order = Order(buyer: "Ann", item: "Tea")
  const said = deliver(send: by_email(net), order)
  said == "Told Ann." and net.asked().count == 1
}

fn main(terminal: Terminal, net: Network) {
  const send = by_email(net.only("mail.example.com"))
  terminal.print(deliver(send, order: Order(buyer: "Ann", item: "Tea")))
}
