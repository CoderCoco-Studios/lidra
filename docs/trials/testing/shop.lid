app Shop "Sell tea, and be able to prove every sale."
  rule paid_once "However often Pay is pressed, the bank takes the money once."
  state order: Status = Open
  state tries: Int = 0

import OrderId, Paid, Payment, pay from Payments

type Status = Open | Paying | Done(paid: Paid)

type Job = Pay(payment: Payment)

error Unknown "Type pay."

action start_paying() {
  tries += 1
  order = Paying
}
action finished(paid: Paid) { order = Done(paid) }

fn jobs(shop: Shop) -> List<Job>
  keeps paid_once
{
  const id = OrderId("A-100")
  if shop.order == Paying { [Pay(Payment(order: id, amount: 4.50))] } else { [] }
}

fn read(line: Text) -> Action fails Unknown {
  if line == "pay" { start_paying() } else { fail Unknown }
}

fn show(shop: Shop) -> Text {
  match shop.order {
    Open => "Pay"
    Paying => "Paying..."
    Done(Yes) => "Thank you!"
    Done(No(why)) => why
    Done(Unsure) => "The bank did not answer. ({shop.tries})"
  }
}

fn main(terminal: system.Terminal, net: system.Network, clock: system.Clock, settings: system.Settings) {
  const bank = settings.words[0] else "https://bank.example.com"
  terminal.run(
    read,
    show,
    jobs,
    work: fn(job) {
      match job {
        Pay(payment) => finished(pay(net, clock, bank, payment))
      }
    },
  )
}
