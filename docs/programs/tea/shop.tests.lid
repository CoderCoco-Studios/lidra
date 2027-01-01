tests for Shop

import Bank from tests Payments

test paid_once: for any trouble: Trouble {
  const bank = Bank()
  const shop = main.start(net: system.Network.mock(services: [bank]))

  step "the bank has a bad day, and Ann presses Pay" {
    bank.becomes(trouble)
    shop.do(Press("Pay"))
    bank.paid.count <= 1
  }
  step "the bank is well again, and Ann presses Pay if it is there" {
    bank.becomes(Fine)
    if shop.shows("Pay") { shop.do(Press("Pay")) }
    shop.shows("Thank you!")
    bank.paid.count == 1
  }
}
