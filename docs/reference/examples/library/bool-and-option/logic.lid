goal Logic "Show that and and or stop as soon as the answer is known."

module Logic for Logic

fn main(terminal: Terminal) {
  const stock: List<Int> = []
  const count = stock.count
  if count > 0 and stock.sum() / count > 10 {
    terminal.print("Well stocked.")
  } else {
    terminal.print("Nothing in stock.")
  }
  const ready = count == 0 or stock.all(fn(n) { n > 0 })
  const shown = if ready { "yes" } else { "no" }
  terminal.print("Ready: {shown}")
}
