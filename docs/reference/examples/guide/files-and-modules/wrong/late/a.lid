module A "A."

const one = 1

import total from B

export fn a() -> Int { total() + one }
