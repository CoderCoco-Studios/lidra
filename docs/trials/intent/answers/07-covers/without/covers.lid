goal Covers "Fetch the titles of a list of books."
  rule line_per_number "One line for each number given, in the order given, repeats too."
  rule asked_once "The site is asked only once for a number, however often it is listed."
  choice few_at_once "Asks for 8 titles at a time. One by one took minutes. All at once lost: hundreds of requests together could get us refused by the library."

module Covers for Covers

const library = "https://books.example.org/title/"
const at_once = 8

fn title_line(net: system.Network, number: Text) -> Text {
  match net.get("{library}{number}") {
    title => "{number}: {title.trimmed()}"
    NetworkError => "{number}: not found"
  }
}

fn titles(net: system.Network, numbers: List<Text>) -> List<Text>
  keeps line_per_number, asked_once, few_at_once
{
  const wanted = numbers.without_repeats()
  const found = wanted.map_together(
    fn(number) { title_line(net, number) },
    limit: at_once,
  )
  var lines: Map<Text, Text> = [:]
  for pair in wanted.paired(found) { lines[pair.left] = pair.right }
  const by_number = lines
  numbers.map(fn(number) { by_number[number] else "{number}: not found" })
}
test titles(
  net: system.Network.mock(["https://books.example.org/title/1": "Dune"]),
  numbers: ["1", "2"],
) == ["1: Dune", "2: not found"]
test line_per_number: titles(
  net: system.Network.mock([
    "https://books.example.org/title/1": "Dune",
    "https://books.example.org/title/3": " Emma ",
  ]),
  numbers: ["3", "1", "3", "2", "1", "2"],
) == [
  "3: Emma",
  "1: Dune",
  "3: Emma",
  "2: not found",
  "1: Dune",
  "2: not found",
]
test asked_once {
  const net = system.Network.mock(["https://books.example.org/title/1": "Dune"])
  const lines = titles(net, numbers: ["1", "2", "1", "2", "1"])
  lines.count == 5 and net.asked().count == 2
}

fn main(terminal: system.Terminal, net: system.Network, settings: system.Settings) {
  const books = net.only("books.example.org")
  for line in titles(net: books, numbers: settings.words) {
    terminal.print(line)
  }
}
