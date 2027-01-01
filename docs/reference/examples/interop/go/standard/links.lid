module Links "Take a web address apart."
  rule host "The host of https://tea.example/green?cup=2 is tea.example."

import parse from go "net/url"
import fields from go "strings"

fn host_of(address: Text) -> Text fails GoError {
  const read = try parse(address)
  try read.hostname()
}

fn run(terminal: system.Terminal) fails GoError {
  const read = try parse("https://tea.example/green?cup=2")
  terminal.print("{try read.scheme()} {try read.hostname()} {try read.path()}")
  const asked = try read.query()
  const cups = asked["cup"] else []
  terminal.print(cups.join(", "))
  terminal.print((try fields(" green   tea ")).join("+"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    GoError as problem => system.exit(1, saying: problem.message)
  }
}

test host: host_of("https://tea.example/green?cup=2") == "tea.example"
