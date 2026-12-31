goal Buffers "Hand texts and bytes to C."

module Variadic for Buffers

import total from c "text.h" for Buffers

fn main(terminal: Terminal) fails CError { terminal.print("{try total(2)}") }
