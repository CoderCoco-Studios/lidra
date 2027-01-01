module Tea "Tell people what their tea costs."

fn main(terminal: system.Terminal) {
  const teas = ["a", "b"]
  terminal.print("Teas: {teas.join(", ")}")
}
