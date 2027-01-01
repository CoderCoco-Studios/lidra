module Unused "Show an import that nothing uses."

import total from Orders

fn one() -> Int { 1 }
test one() == 1
