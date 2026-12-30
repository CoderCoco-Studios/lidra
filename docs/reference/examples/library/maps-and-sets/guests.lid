goal Guests "Compare who was invited with who came."

module Guests for Guests

fn names(set: Set<Text>) -> Text {
  var all: List<Text> = []
  for name in set { all = all.add(name) }
  all.join(", ")
}
test names(Set(["Ann", "Bo", "Ann"])) == "Ann, Bo"

fn main(terminal: Terminal) {
  const invited = Set(["Ann", "Bo", "Mira", "Tom"])
  var came: Set<Text> = Set([])
  for name in ["Mira", "Ann", "Zoe", "Ann"] { came = came.add(name) }
  terminal.print("{came.count} came: {names(came)}")
  terminal.print("Invited and came: {names(invited.both(came))}")
  terminal.print("Stayed away: {names(invited.without(came))}")
  terminal.print("Not invited: {names(came.without(invited))}")
  terminal.print("Everyone: {names(invited.either(came))}")
  if came.contains("Zoe") { terminal.print("Zoe came.") }
}
