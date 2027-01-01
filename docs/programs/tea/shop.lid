app Shop "Sell tea, and be able to prove every sale."
  rule paid_once "However often Pay is pressed, the bank takes the money once."
  rule never_guesses "When the bank did not answer, the screen says so."
  state order: Status = Open

import OrderId, Paid, Payment, pay from Payments

type Status = Open | Paying | Done(paid: Paid)

type Job = Pay(payment: Payment)

const bank_address = "https://bank.example.com"
const tea = Payment(order: OrderId("A-100"), amount: 4.50)

action start_paying() { order = Paying }
action finished(paid: Paid) { order = Done(paid) }

fn jobs(shop: Shop) -> List<Job>
  keeps paid_once
{
  if shop.order == Paying { [Pay(tea)] } else { [] }
}

fn work(
  job: Job,
  net: system.Network,
  clock: system.Clock,
  bank: Text,
) -> Action {
  match job {
    Pay(payment) => finished(pay(net, clock, bank, payment))
  }
}

view Front(shop: Shop)
  keeps never_guesses
{
  Page(title: "Tea, 4.50") {
    match shop.order {
      Open => Button(label: "Pay", press: start_paying())
      Paying => Words("Paying...")
      Done(Yes) => Words("Thank you!")
      Done(No(why)) => Words(why)
      Done(Unsure) => {
        Words("The bank did not answer.")
        Button(label: "Pay", press: start_paying())
      }
    }
  }
}

fn main(screen: system.Screen, net: system.Network, clock: system.Clock) {
  screen.run(
    Front,
    jobs,
    work: fn(job) { work(job, net, clock, bank: bank_address) },
  )
}

test never_guesses: doing [Press("Pay")] shows ["The bank did not answer."]
