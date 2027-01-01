tests for Kettle

export mock Maker at "https://maker.example.com" {
  state orders: List<Order> = []

  action answer(request: Request) -> Answer {
    const order: Order = Json.read(request.body.to_text())
    const known = orders.any(fn(old) { old.id == order.id })
    if not known { orders = orders.add(order) }
    Answer.text("ok")
  }
}

export test fn sample() -> Order { Order.mock(id: "A-1") }

test once: for any trouble: Trouble {
  const maker = Maker()
  const net = system.Network.mock(services: [maker])
  const clock = system.Clock.mock()
  const order = sample()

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

test {
  swap price_today with fn(_) { 10 } "The real price changes every day."
  const program = main.start(net: system.Network.mock(services: [Maker()]))
  program.read() == ["Ordered for 10."]
}
