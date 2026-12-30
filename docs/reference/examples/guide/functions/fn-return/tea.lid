goal Tea "Tell people what their tea costs."

module Tea for Tea

fn main(terminal: Terminal) {
  const first = fn(words: List<Text>) {
    for word in words {
      if word != "" { return word }
    }
    "none"
  }
  terminal.print(first(["", "tea"]))
}
