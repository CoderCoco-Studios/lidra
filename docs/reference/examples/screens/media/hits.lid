goal Hits "Count hits, and play a blip for each."

app Hits for Hits
  state hits: List<Int> = []

import blip from file "blip.wav"

action hit() { hits = hits.add(hits.count + 1) }

view Front(game: Hits) {
  Page(title: "Hits") {
    Button(label: "Hit", press: hit())
    Words("{game.hits.count} hits")
    for id in game.hits keyed id { Sound(from: Packed(blip), playing: true) }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [Press("Hit"), Press("Hit")] shows ["2 hits"]
