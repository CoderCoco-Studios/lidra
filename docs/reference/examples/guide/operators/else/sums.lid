goal Sums "Show how Lidra works out a line."

module Sums for Sums

error NoName "Nobody is at that position."

fn name_at(names: List<Text>, at: Int) -> Text fails NoName {
  names[at] else fail NoName
}

fn first_or_guest(names: List<Text>, nick: Option<Text>) -> Text {
  nick else names[0] else "guest"
}

fn main(terminal: Terminal) {
  const names = ["Ann", "Bo"]
  terminal.print(first_or_guest(names, nick: None))
  terminal.print(first_or_guest(names: [], nick: None))
  terminal.print(first_or_guest(names, nick: Some("Annie")))
  var shown = 0
  for at in 0 until 5 {
    const name = names[at] else break
    terminal.print(name)
    shown += 1
  }
  terminal.print("{shown}")
  match name_at(names, at: 9) {
    name => terminal.print(name)
    NoName as problem => terminal.print(problem.message)
  }
}
