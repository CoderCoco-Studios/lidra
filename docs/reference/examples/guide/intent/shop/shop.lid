module Shop "Sell tea over a counter."
  choice cents "Money is whole cents. Decimal lost: the till counts coins."

import receipt from Receipts

fn main(terminal: system.Terminal) { terminal.print(receipt(250)) }
