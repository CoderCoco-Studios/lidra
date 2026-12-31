goal Written "Show the forms in which a number is written as text."

module Written for Written

fn main(terminal: Terminal) {
  const count = 1234567
  const price = 1234.5
  const ratio = Float(2) / Float(3)
  terminal.print(
    "{count} | {count.to_text(grouped: true)} | {count.to_text(base: 16)} | {count.to_text(places: 2, grouped: true)}",
  )
  terminal.print(
    "{price} | {price.to_text(places: 2)} | {price.to_text(places: 2, grouped: true)} | {price.to_text(places: 0)}",
  )
  terminal.print("{ratio} | {ratio.to_text(places: 3)}")
  const id = 42.to_text().padded(to: 6, with: "0")
  terminal.print(id)
}
