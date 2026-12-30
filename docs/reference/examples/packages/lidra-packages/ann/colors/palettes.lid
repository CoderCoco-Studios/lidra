goal Palettes "Colors that go together."

module Palettes for Palettes

import Shade from Colors

export fn both() -> List<Shade> { [Light, Dark] }
test both().count == 2
