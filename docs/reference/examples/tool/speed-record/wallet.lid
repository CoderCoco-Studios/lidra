module Wallet "Show what is in the bank, and pay from it."
  rule tells_truth "The balance shown is the one the bank gives."

type Balance {
  owner: Text
  amount: Int
}

type Payment {
  amount: Int
}

const bank = "http://127.0.0.1:8765"

fn balance(net: system.Network, key: Text) -> Int
  fails NetworkError, NotText, BadJson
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

fn pay(net: system.Network, amount: Int) -> Int fails NetworkError {
  const asked = Request.to(
    address: "{bank}/payments",
    method: "POST",
    body: Json.write(Payment(amount)).bytes,
  )
  const answer = try net.ask(asked)
  answer.status
}

fn run(
  terminal: system.Terminal,
  net: system.Network,
  settings: system.Settings,
)
  fails NetworkError, NotText, BadJson
{
  const key = settings.variable("BANK_KEY") else ""
  terminal.print("{try balance(net, key)}")
}

fn main(
  terminal: system.Terminal,
  net: system.Network,
  settings: system.Settings,
)
  exits 1
{
  match run(terminal, net, settings) {
    NetworkError | NotText | BadJson as problem => system.exit(
      1,
      saying: problem.message,
    )
  }
}
