module Tea "Tell people what their tea costs."

const prices = [2.50, 3.00, 4.25]
const dearest = prices.largest() else 0
export const vat = 0.2

fn main(terminal: system.Terminal) { terminal.print("{dearest} {vat}") }
