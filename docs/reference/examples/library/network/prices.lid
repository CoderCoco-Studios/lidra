goal Prices "Show a Network that stands in for the real one in tests."

module Prices for Prices

const shop = "https://shop.example.com"

fn price(net: Network, clock: Clock, tea: Text) -> Text
  fails TooSlow, NetworkError
{
  try clock.within(
    limit: 5.seconds,
    do: fn() { try net.get("{shop}/price/{tea}") },
  )
}
test {
  const net = Network.mock(["https://shop.example.com/price/green": "4.50"])
  price(net, clock: Clock.mock(), tea: "green") == "4.50"
}
test price(
  net: Network.mock(never_answers: ["https://shop.example.com/price/green"]),
  clock: Clock.mock(),
  tea: "green",
) fails TooSlow

fn by_path(request: Request) -> Answer {
  match request.path {
    "/price/{tea}" => Answer.text("{tea.characters.count}.00")
    _ => Answer.none()
  }
}
test {
  const net = Network.mock(by: by_path)
  price(net, clock: Clock.mock(), tea: "black") == "5.00"
  net.ask(Request.to("{shop}/stock")).status == 404
  net.asked().count == 2
}
test Network.mock(by: by_path)
  .only("shop.example.com")
  .get("https://other.example.com/") fails NetworkError(
  address: "https://other.example.com/",
  status: None,
  why: "only shop.example.com may be reached here",
)

fn heard(net: Network) -> List<Text> fails NetworkError {
  var all: List<Text> = []
  try with line = net.connect("wss://shop.example.com/news") {
    try line.send("hello")
    for message in try line.messages() { all = all.add(message) }
  }
  all
}
test heard(Network.mock([
  "wss://shop.example.com/news": "tea is in\nmilk is out",
])) == ["tea is in", "milk is out"]

fn main(terminal: Terminal, net: Network, clock: Clock)
  fails TooSlow, NetworkError
{
  terminal.print(try price(net, clock, tea: "green"))
}
