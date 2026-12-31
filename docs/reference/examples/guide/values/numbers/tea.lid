goal Tea "Tell people what their tea costs."

module Tea for Tea

fn main(terminal: Terminal) {
  const million = 1_000_000
  const mask = 0xFF
  const bits = 0b1010
  const quarter = 0.25
  const big = 1.5e9
  const small = 2e-3
  terminal.print("{million} {mask} {bits} {quarter} {big} {small}")
  const f: Float = 0.1
  const i: Int8 = 5
  const d: Decimal = 3
  terminal.print("{f} {i} {d}")
}
