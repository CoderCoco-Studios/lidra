goal Invoice "Work out what a customer pays."
  rule rates_add_up "The VAT of the rate lines adds up to the VAT line."
  choice vat_by_line "Rounds VAT on each line, then adds. Rounding once per rate lost: it moves totals."

module Invoice for Invoice

type Line {
  item: Text
  price: Decimal
  rate: Int
}

error BadLine(line: Text) "Cannot read \"{line}\"."

fn vat(line: Line) -> Decimal { (line.price * line.rate / 100).round(2) }
test vat(Line(item: "tea", price: 1.99, rate: 21)) == 0.42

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

fn at_rate(rate: Int, lines: List<Line>) -> Text
  keeps vat_by_line
{
  const net = lines.map(fn(line) { line.price }).sum()
  const tax = lines.map(vat).sum()
  "{rate}% on {net.to_text(places: 2)}: {tax.to_text(places: 2)}"
}

test vat_by_line: at_rate(
  rate: 21,
  lines: [
    Line(item: "gum", price: 0.07, rate: 21),
    Line(item: "gum", price: 0.07, rate: 21),
  ],
) == "21% on 0.14: 0.02"

fn invoice(lines: List<Line>) -> List<Text>
  keeps rates_add_up
{
  const net = lines.map(fn(line) { line.price }).sum()
  const tax = lines.map(vat).sum()
  const rates = lines.grouped_by(fn(line) { line.rate })
    .entries()
    .sorted_by(fn(entry) { entry.key })
    .map(fn(entry) { at_rate(rate: entry.key, lines: entry.value) })
  ["net {net.to_text(places: 2)}", "VAT {tax.to_text(places: 2)}"].joined(rates)
    .add("to pay {(net + tax).to_text(places: 2)}")
}
test invoice([Line(item: "tea", price: 10, rate: 21)]) == [
  "net 10.00",
  "VAT 2.10",
  "21% on 10.00: 2.10",
  "to pay 12.10",
]
test invoice([
  Line(item: "tea", price: 1.99, rate: 21),
  Line(item: "bread", price: 2.45, rate: 9),
]) == [
  "net 4.44",
  "VAT 0.64",
  "9% on 2.45: 0.22",
  "21% on 1.99: 0.42",
  "to pay 5.08",
]
test rates_add_up: invoice([
  Line(item: "gum", price: 0.07, rate: 21),
  Line(item: "gum", price: 0.07, rate: 21),
  Line(item: "bun", price: 0.07, rate: 9),
]) == [
  "net 0.21",
  "VAT 0.03",
  "9% on 0.07: 0.01",
  "21% on 0.14: 0.02",
  "to pay 0.24",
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
