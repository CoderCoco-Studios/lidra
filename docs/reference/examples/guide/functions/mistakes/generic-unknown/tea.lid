goal Tea "Tell people what their tea costs."

module Tea for Tea

fn empty<T>() -> List<T> { [] }

fn main(terminal: Terminal) {
  const items = empty()
  terminal.print("{items.count}")
}
