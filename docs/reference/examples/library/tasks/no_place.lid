module NoPlace "Show a change at a place that is not there."

fn main(terminal: system.Terminal, settings: system.Settings) {
  const cells = Locked(start: [0, 0, 0], why: "Any task may mark any cell.")
  cells.change_at(
    place: 3 + settings.words.count,
    by: fn(count) { count + 1 },
  )
  terminal.print("{cells.value.count}")
}
