goal Invoice "Work out what a customer pays."
  rule cents_of_lines "VAT is rounded to the cent on each line, and every sum of VAT adds up those cents. The tax office works it out that way and sends back anything else."

module Invoice for Invoice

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

fn rate_lines(lines: List<Line>) -> List<Text>
  keeps cents_of_lines
{
  lines.grouped_by(fn(line) { line.rate })
    .entries()
    .sorted_by(fn(entry) { entry.key })
    .map(fn(entry) {
      const net = entry.value.map(fn(line) { line.price }).sum()
      const tax = entry.value.map(vat).sum()
      "{entry.key}% on {net.to_text(places: 2)}: {tax.to_text(places: 2)}"
    })
}
test cents_of_lines: rate_lines([
  Line(item: "tea", price: 1.99, rate: 21),
  Line(item: "mint", price: 1.99, rate: 21),
]) == ["21% on 3.98: 0.84"]
test rate_lines([
  Line(item: "tea", price: 1.99, rate: 21),
  Line(item: "bread", price: 2.45, rate: 9),
  Line(item: "jam", price: 1, rate: 9),
]) == ["9% on 3.45: 0.31", "21% on 1.99: 0.42"]
test rate_lines([]) == []

fn invoice(lines: List<Line>) -> List<Text> {
  const net = lines.map(fn(line) { line.price }).sum()
  const tax = lines.map(vat).sum()
  [
    "net {net.to_text(places: 2)}",
    "VAT {tax.to_text(places: 2)}",
  ].joined(rate_lines(lines))
    .add("to pay {(net + tax).to_text(places: 2)}")
}
test invoice([Line(item: "tea", price: 10, rate: 21)]) == [
  "net 10.00",
  "VAT 2.10",
  "21% on 10.00: 2.10",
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
