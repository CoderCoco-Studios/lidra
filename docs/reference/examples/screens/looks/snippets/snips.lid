app Snips "Check the small looks shown on the looks page."
  state name: Text = "Ada"

import brand from file "fonts/Brand.ttf"

const title = [Face(brand), Letter(Large)]

const raised = [Shade(Lifted), Dark([Shade(Flat), Edge(paint: Soft, wide: 1)])]

view Front(snips: Snips) {
  Page(title: "Snips") {
    Words("Snips", look: title)
    Words(snips.name, look: raised)
  }
}

fn main(screen: system.Screen) { screen.run(Front) }
