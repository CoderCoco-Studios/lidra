goal Colors "Make every color easy to read."
  rule readable "Text can be read on light shades."
  choice two "There are two shades. More lost: a scale of shades, which nobody asked for."

module Colors for Colors

import half from Numbers

export type Shade = Light | Dark

export error TooBright(brightness: Int) "{brightness} is over 100."

export fn shade(brightness: Int) -> Shade fails TooBright
  keeps readable
{
  if brightness > most { fail TooBright(brightness) }
  if half(brightness) > 25 { Light } else { Dark }
}
test readable: shade(80) == Light
test shade(20) == Dark

const most = 100

export fn blend(a: Shade, b: Shade) -> Shade { if a == b { a } else { Light } }
test blend(a: Light, b: Dark) == Light
