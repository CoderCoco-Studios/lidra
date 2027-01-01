module Variadic "Hand texts and bytes to C."

import total from c "text.h"

fn main(terminal: Terminal) fails CError { terminal.print("{try total(2)}") }
