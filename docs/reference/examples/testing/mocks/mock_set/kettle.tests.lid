tests for Kettle

mock Maker at "https://maker.example.com" {
  state orders: List<Order> = []

  action answer(request: Request) -> Answer {
    const order: Order = Json.read(request.body.to_text())
    orders = orders.add(order)
    Answer.text("ok")
  }
}

test {
  const maker = Maker()
  maker.orders = []
  maker.orders.count == 0
}
