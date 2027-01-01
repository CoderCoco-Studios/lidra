module Tea "Tell people what their tea costs."

fn main(terminal: system.Terminal) {
  const first = fn(words: List<Text>) {
    for word in words {
      if word != "" { return word }
    }
    "none"
  }
  terminal.print(first(["", "tea"]))
}
