module Bill "Split a bill so that nobody feels cheated."
  rule adds_up "The shares add up to the whole bill."
  rule whole_cents "An amount is in whole cents and is not negative."
  choice first_pay_more "Leftover cents go to the first people. Rounding up lost: the table would overpay."
  choice asks_when_bare "With no words after its name the program asks. Printing help lost: at a table, people answer questions faster than they read."

type Share {
  name: Text
  cents: Int
}

error NobodyPays "A bill needs at least one person."
error BadAmount(typed: Text) "\"{typed}\" is not an amount of money, such as 12.50."
error NoAnswer "The input ended before the question was answered."

fn split(cents: Int, people: Int) -> List<Int> fails NobodyPays
  keeps adds_up, first_pay_more
{
  if people < 1 { fail NobodyPays }
  const each = cents.quotient(people)
  const extra = cents.remainder(people)
  var shares: List<Int> = []
  for person in 1 to people {
    shares = shares.add(if person <= extra { each + 1 } else { each })
  }
  shares
}
test adds_up: split(cents: 1000, people: 3) == [334, 333, 333]
test first_pay_more: split(cents: 5, people: 2) == [3, 2]
test split(cents: 1000, people: 0) fails NobodyPays

fn read_cents(typed: Text) -> Int fails BadAmount
  keeps whole_cents
{
  const amount = match Decimal(typed) {
    number => number * 100
    NotANumber => fail BadAmount(typed)
  }
  if amount < 0 or amount != amount.floor() { fail BadAmount(typed) }
  match amount.whole() {
    whole => whole
    TooBig => fail BadAmount(typed)
  }
}
test read_cents("12.50") == 1250
test read_cents("7") == 700
test whole_cents: read_cents("0.125") fails BadAmount("0.125")
test whole_cents: read_cents("-3") fails BadAmount("-3")
test read_cents("lots") fails BadAmount("lots")

fn money(cents: Int) -> Text { (cents / 100).to_text(places: 2) }
test money(1250) == "12.50"
test money(5) == "0.05"

fn divided(cents: Int, names: List<Text>) -> List<Share> fails NobodyPays {
  const parts = try split(cents, people: names.count)
  names.paired(with: parts)
    .map(fn(pair) { Share(name: pair.left, cents: pair.right) })
}
test divided(cents: 1000, names: ["Ann", "Bo", "Cy"]) == [
  Share(name: "Ann", cents: 334),
  Share(name: "Bo", cents: 333),
  Share(name: "Cy", cents: 333),
]

fn report(cents: Int, names: List<Text>) -> List<Text> fails NobodyPays {
  const lines = try divided(cents, names)
  lines.map(fn(share) { "{share.name} pays {money(share.cents)}" })
}

fn asked(terminal: system.Terminal, question: Text) -> Text fails NoAnswer {
  terminal.ask(question) else fail NoAnswer
}

fn from_questions(terminal: system.Terminal) -> List<Text>
  fails NobodyPays, BadAmount, NoAnswer
  keeps asks_when_bare
{
  const total = try read_cents(asked(terminal, question: "Total? "))
  const names = try asked(terminal, question: "Who pays? ")
  try report(cents: total, names: names.words())
}
test asks_when_bare {
  const terminal = system.Terminal.mock(typed: ["45.80", "Ann Bo Cy"])
  from_questions(terminal) == [
    "Ann pays 15.27",
    "Bo pays 15.27",
    "Cy pays 15.26",
  ]
}
test from_questions(system.Terminal.mock(typed: ["45.80"])) fails NoAnswer

fn run(terminal: system.Terminal, settings: system.Settings)
  fails NobodyPays, BadAmount, NoAnswer
{
  const lines = match settings.words {
    [] => try from_questions(terminal)
    [amount, ..names] => try report(cents: read_cents(amount), names)
  }
  for line in lines { terminal.print(line) }
}

fn main(terminal: system.Terminal, settings: system.Settings) exits 1 {
  match run(terminal, settings) {
    NobodyPays | BadAmount | NoAnswer as problem => system.exit(
      1,
      saying: problem.message,
    )
  }
}
