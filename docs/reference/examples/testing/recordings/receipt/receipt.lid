goal Receipt "Print a receipt that a buyer can check line by line."
  rule shows_total "The last line is the total of the lines above it."

module Receipt for Receipt

type Line {
  name: Text
  cents: Int
}

fn money(cents: Int) -> Text {
  const part = cents.remainder(100)
  const pad = if part < 10 { "0" } else { "" }
  "{cents.quotient(100)}.{pad}{part}"
}

fn receipt(lines: List<Line>) -> Text
  keeps shows_total
{
  var text = "RECEIPT\n"
  var total = 0
  for line in lines {
    text = "{text}{line.name}  {money(line.cents)}\n"
    total += line.cents
  }
  "{text}TOTAL  {money(total)}"
}

const sample = [Line(name: "Tea", cents: 450), Line(name: "Scone", cents: 305)]

test shows_total: receipt(sample) == saved("receipt")

fn main(terminal: Terminal) { terminal.print(receipt(sample)) }
