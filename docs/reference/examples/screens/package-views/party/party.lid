app Party "Play an animation, and let the person stop it."
  state playing: Bool = true

import Animation from lidra "codercoco-studios/animation"
import slide from file "slide.lottie"

action turn() { playing = not playing }

view Front(party: Party) {
  Page(title: "Party") {
    Animation(
      label: "A sliding square",
      file: slide.bytes,
      playing: party.playing,
      look: [Width(200), Height(100)],
    )
    Button(
      label: if party.playing { "Stop" } else { "Play" },
      press: turn(),
    )
  }
}

fn main(screen: system.Screen) { screen.run(Front) }

test Front(Party()).read() == ["Party", "A sliding square", "Stop"]
test doing [Press("Stop")] shows ["A sliding square", "Play"]
