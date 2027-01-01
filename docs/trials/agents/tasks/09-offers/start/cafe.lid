module Cafe "Work out what a table pays."
  rule exact "The bill is exact to the cent, and never rounded before the end."

export type Line {
  item: Text
  price: Decimal
  count: Int
}

error BadLine(line: Text) "Cannot read \"{line}\"."

fn sum(lines: List<Line>) -> Decimal
  keeps exact
{
  lines.map(fn(line) { line.price * line.count }).sum()
}
test exact: sum([Line(item: "Tea", price: 2.35, count: 2)]) == 4.70

fn read_line(line: Text) -> Line fails BadLine {
  match line {
    "{count} {item} {price}" => match Int(count) {
      number => match Decimal(price) {
        each => Line(item, price: each, count: number)
        NotANumber => fail BadLine(line)
      }
      NotANumber => fail BadLine(line)
    }
    _ => fail BadLine(line)
  }
}
test read_line("2 tea 2.35") == Line(item: "tea", price: 2.35, count: 2)
test read_line("tea") fails BadLine("tea")

fn bill(lines: List<Line>) -> Text { "To pay: {sum(lines).to_text(places: 2)}" }
test bill([Line(item: "Tea", price: 2.35, count: 2)]) == "To pay: 4.70"

fn run(terminal: system.Terminal, settings: system.Settings) fails BadLine {
  terminal.print(bill(try settings.words.map(read_line)))
}

fn main(terminal: system.Terminal, settings: system.Settings) exits 1 {
  match run(terminal, settings) {
    BadLine as problem => system.exit(1, saying: problem.message)
  }
}
