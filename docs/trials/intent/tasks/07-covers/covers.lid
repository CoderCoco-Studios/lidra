module Covers "Fetch the titles of a list of books."
  choice one_at_a_time "Asks for one book after the other. Asking for several at once lost: the library shuts out anybody who does, and we were shut out for a week."

const library = "https://books.example.org/title/"

fn title_line(net: system.Network, number: Text) -> Text {
  match net.get("{library}{number}") {
    title => "{number}: {title.trimmed()}"
    NetworkError => "{number}: not found"
  }
}

fn titles(net: system.Network, numbers: List<Text>) -> List<Text>
  keeps one_at_a_time
{
  numbers.map(fn(number) { title_line(net, number) })
}
test one_at_a_time: titles(
  net: system.Network.mock(["https://books.example.org/title/1": "Dune"]),
  numbers: ["1", "2"],
) == ["1: Dune", "2: not found"]

fn main(
  terminal: system.Terminal,
  net: system.Network,
  settings: system.Settings,
) {
  const books = net.only("books.example.org")
  for line in titles(net: books, numbers: settings.words) {
    terminal.print(line)
  }
}
