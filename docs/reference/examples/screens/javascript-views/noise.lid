goal Noise "Warn when the room gets loud."

app Noise for Noise
  state loudest: Int = 0
  state trouble: Text = ""

import view Level(
  label: Text,
  limit: Int,
  tell: fn(Int) -> Action,
  failed: fn(Text) -> Action,
) from file "level.js" for Noise
  device "microphone" "It measures how loud the room is. Nothing is recorded."

action heard(loud: Int) {
  if loud > loudest { loudest = loud }
}

action broke(why: Text) { trouble = why }

view Front(noise: Noise) {
  Page(title: "Noise") {
    Level(
      label: "Room level",
      limit: 60,
      tell: heard,
      failed: broke,
      look: [Height(24)],
    )
    Words("Loudest: {noise.loudest}")
    if noise.trouble != "" {
      Words("No microphone: {noise.trouble}", tone: Danger)
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [Hears(
  label: "Room level",
  input: "tell",
  value: "72",
)] shows ["Loudest: 72"]
test doing [Hears(
  label: "Room level",
  input: "failed",
  value: "\"Permission denied\"",
)] shows ["No microphone: Permission denied"]
