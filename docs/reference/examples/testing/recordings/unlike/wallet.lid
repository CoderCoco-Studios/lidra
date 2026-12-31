goal Wallet "Show what is in the bank, and pay from it."
  rule tells_truth "The balance shown is the one the bank gives."

module Wallet for Wallet

type Balance {
  owner: Text
  amount: Int
}

type Payment {
  amount: Int
}

const bank = "http://127.0.0.1:8765"

fn balance(net: Network, key: Text) -> Int fails NetworkError, NotText, BadJson
  keeps tells_truth
{
  const asked = Request.to(
    address: "{bank}/balance?of=ann",
    headers: ["x-key": key],
  )
  const answer = try net.ask(asked)
  const read: Balance = try Json.read(answer.body.to_text())
  read.amount
}

fn pay(net: Network, amount: Int) -> Int fails NetworkError {
  const asked = Request.to(
    address: "{bank}/payments",
    method: "POST",
    body: Json.write(Payment(amount)).bytes,
  )
  const answer = try net.ask(asked)
  answer.status
}

fn main(terminal: Terminal, net: Network, settings: Settings)
  fails NetworkError, NotText, BadJson
{
  const key = settings.variable("BANK_KEY") else ""
  terminal.print("{try balance(net, key)}")
}
