goal Payments in Shop "Take money for an order through the bank."

module Payments for Payments

export type OrderId: Text "Identifies one order."

export type Payment {
  order: OrderId
  amount: Decimal
}

export type Paid = Yes | No(why: Text) | Unsure

const patience = 10.seconds

export fn pay(
  net: Network,
  clock: Clock,
  bank: Text,
  payment: Payment,
) -> Paid {
  const ask = fn() {
    try net.ask(Request.to(
      address: "{bank}/payments",
      method: "POST",
      body: Json.write(payment).bytes,
    ))
  }
  match clock.within(limit: patience, do: ask) {
    answer => if answer.status == 200 { Yes } else { Unsure }
    TooSlow => Unsure
    NetworkError => Unsure
  }
}
