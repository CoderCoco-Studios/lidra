goal Tally "Add up what each person paid, with no imports."

module Tally for Tally

fn paid(lines: List<Text>) -> Map<Text, Decimal> fails NotANumber {
  var totals: Map<Text, Decimal> = [:]
  for line in lines {
    const name = line.before(":") else continue
    const amount = try Decimal(line.after(":") else "")
    totals[name] = (totals[name] else 0) + amount
  }
  totals
}
test paid(["Ann: 2.50", "Bo: 4", "Ann: 1.25"]) == ["Ann": 3.75, "Bo": 4]
test paid(["Ann: lots"]) fails NotANumber("lots")

fn main(terminal: Terminal) {
  const totals = match paid(["Ann: 2.50", "Bo: 4", "Ann: 1.25", "Mira: 12"]) {
    found => found
    NotANumber as problem => {
      terminal.complain(problem.message)
      return
    }
  }
  for entry in totals.entries().sorted_by(
    fn(entry) { entry.value },
    largest_first: true,
  ) {
    const name = entry.key.padded_end(to: 6, with: " ")
    terminal.print("{name}{entry.value.to_text(places: 2)}")
  }
}
