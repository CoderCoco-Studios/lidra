module Invoice "Work out what a customer pays."
  rule cents_of_lines "VAT is rounded to the cent on each line, and every sum of VAT adds up those cents. The tax office works it out that way and sends back anything else."

type Line {
  item: Text
  price: Decimal
  rate: Int
}

error BadLine(line: Text) "Cannot read \"{line}\"."

fn vat(line: Line) -> Decimal
  keeps cents_of_lines
{
  (line.price * line.rate / 100).round(2)
}
test cents_of_lines: vat(Line(item: "tea", price: 1.99, rate: 21)) == 0.42

fn read_line(text: Text) -> Line fails BadLine {
  match text.split(",") {
    [item, price, rate] => match Decimal(price) {
      each => match Int(rate) {
        percent => Line(item, price: each, rate: percent)
        NotANumber => fail BadLine(text)
      }
      NotANumber => fail BadLine(text)
    }
    _ => fail BadLine(text)
  }
}
test read_line("tea") fails BadLine("tea")

fn invoice(lines: List<Line>) -> List<Text> {
  const net = lines.map(fn(line) { line.price }).sum()
  const tax = lines.map(vat).sum()
  [
    "net {net.to_text(places: 2)}",
    "VAT {tax.to_text(places: 2)}",
    "to pay {(net + tax).to_text(places: 2)}",
  ]
}
test invoice([Line(item: "tea", price: 10, rate: 21)]) == [
  "net 10.00",
  "VAT 2.10",
  "to pay 12.10",
]

fn run(terminal: system.Terminal, settings: system.Settings) fails BadLine {
  const lines = try settings.words.map(read_line)
  for line in invoice(lines) { terminal.print(line) }
}

fn main(terminal: system.Terminal, settings: system.Settings) exits 1 {
  match run(terminal, settings) {
    BadLine as problem => system.exit(1, saying: problem.message)
  }
}
