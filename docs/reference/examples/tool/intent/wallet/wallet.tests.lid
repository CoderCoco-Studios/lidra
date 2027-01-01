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
