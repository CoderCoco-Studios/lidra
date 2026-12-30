goal Tea "Tell people what their tea costs."

module Tea for Tea

fn first_long(words: List<Text>) -> Text {
  for word in words {
    if word.characters.count > 4 { return word }
  }
  "none"
}

fn greet(terminal: Terminal, name: Text) {
  if name == "" { return }
  terminal.print("Hello, {name}")
}

fn main(terminal: Terminal) {
  terminal.print(first_long(["tea", "biscuit", "cake"]))
  greet(terminal, name: "")
  greet(terminal, name: "Ann")
}
