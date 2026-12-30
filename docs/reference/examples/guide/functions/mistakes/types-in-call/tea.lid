goal Tea "Tell people what their tea costs."

module Tea for Tea

fn pair<T>(item: T) -> List<T> { [item, item] }

fn main(terminal: Terminal) {
  const teas = pair<Text>("tea")
  terminal.print(teas.join(" and "))
}
