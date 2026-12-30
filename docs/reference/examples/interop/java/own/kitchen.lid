goal Kitchen "Make tea with a Java class of our own."

module Kitchen for Kitchen

import Tea, Leaf, Strength, Pot from java "Tea.java" for Kitchen

fn main(terminal: Terminal) fails JavaError {
  terminal.print("{try Tea.cups()} cups")

  const leaf = try Tea.more(Leaf(name: "Assam", grams: 8))
  terminal.print("{leaf.name} {leaf.grams}")
  match try Tea.of(leaf) {
    Mild => terminal.print("mild")
    VeryStrong => terminal.print("very strong")
  }

  terminal.print((try Tea.origin("Assam")) else "unknown")
  terminal.print((try Tea.origin("Sencha")) else "unknown")

  const loud = try Tea.each(
    names: ["assam", "sencha"],
    change: fn(name) { name.uppercase() },
  )
  terminal.print(loud.join(", "))

  const pot = try Pot("Brown Betty")
  const same = try pot.fill(cups: 3)
  terminal.print(
    "{try same.get_cups()} in {try pot.name()}: {try pot.to_text()}",
  )
}
