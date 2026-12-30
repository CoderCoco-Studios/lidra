goal Stock "Keep the count of each thing on a shelf."

module Stock for Stock

fn main(terminal: Terminal) {
  var stock = ["tea": 5, "milk": 2]
  stock["jam"] = 1
  stock["tea"] = (stock["tea"] else 0) + 4
  stock = stock.remove("milk")
  for name, count in stock { terminal.print("{name}: {count}") }
  const eggs = stock["eggs"] else 0
  terminal.print("eggs: {eggs}")
  const names = stock.keys().sorted().join(", ")
  terminal.print(
    "{stock.count} kinds: {names}. {stock.values().sum()} things in all.",
  )
}
