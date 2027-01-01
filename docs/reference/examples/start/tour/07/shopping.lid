module Shopping "Keep a shopping list."

fn main(terminal: system.Terminal) {
  const list = ["milk", "eggs"]
  const longer = list.add("tea")
  const first = longer[0] else "nothing"
  const eighth = longer[7] else "nothing"
  terminal.print(list.join(", "))
  terminal.print(longer.join(", "))
  terminal.print("{longer.count} things, first {first}, eighth {eighth}")
  terminal.print(longer.sorted().join(", "))
}
