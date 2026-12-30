goal Paint "Paint walls in colors that can be read."

module Paint for Paint

import shade, Shade, TooBright from lidra "ann/colors" for Paint
import both from lidra "ann/colors" module "Palettes" for Paint

fn wall(brightness: Int) -> Text {
  match shade(brightness) {
    Light => "a light wall"
    Dark => "a dark wall"
    TooBright(brightness: asked) => "no wall as bright as {asked}"
  }
}
test wall(80) == "a light wall"
test wall(120) == "no wall as bright as 120"

fn main(terminal: Terminal) {
  terminal.print(wall(80))
  terminal.print(wall(120))
  terminal.print("{both().count} shades")
}
