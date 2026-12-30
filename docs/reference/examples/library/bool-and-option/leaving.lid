goal Leaving "Show what else can do when there is nothing."

module Leaving for Leaving

fn doubled(found: Option<Int>) -> Option<Int> {
  if found is Some(n) { Some(n * 2) } else { None }
}
test doubled(Some(4)) == Some(8)
test doubled(None) == None

fn first_word(text: Text) -> Option<Text> {
  const first = text.words().first() else return None
  Some(first.uppercase())
}
test first_word("tea time") == Some("TEA")
test first_word("") == None

fn top(stack: List<Int>) -> Int {
  stack.last() else bug "The stack is never empty here."
}
test top([1, 2]) == 2

fn values(lines: List<Text>) -> List<Text> {
  var found: List<Text> = []
  for line in lines {
    const value = line.after("=") else continue
    found = found.add(value)
  }
  found
}
test values(["a=1", "nothing", "b=2"]) == ["1", "2"]

fn shown(found: Option<Int>) -> Text {
  match found {
    Some(0) => "zero"
    _ => "something else"
  }
}
test shown(None) == "something else"
test "a".bytes == "a".bytes

fn main(terminal: Terminal) {
  terminal.print(first_word("tea time") else "nothing")
  terminal.print(values(["a=1", "nothing", "b=2"]).join(" "))
  terminal.print("{top([])}")
}
