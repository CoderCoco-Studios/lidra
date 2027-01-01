module Tea "Tell people what their tea costs."

fn pair<T>(item: T) -> List<T> { [item, item] }

fn main(terminal: system.Terminal) {
  const teas = pair<Text>("tea")
  terminal.print(teas.join(" and "))
}
