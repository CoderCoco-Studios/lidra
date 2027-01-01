module Palettes "Colors that go together."

import Shade from Colors

export fn both() -> List<Shade> { [Light, Dark] }
test both().count == 2
