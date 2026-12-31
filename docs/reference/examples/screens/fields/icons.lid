goal Icons "Switch between two places with pictured tabs."

app Icons for Icons
  state settings: Bool = false

import home from file "home.png"
import gear from file "gear.png"

action show(there: Bool) { settings = there }

view Front(icons: Icons) {
  Page(title: "Icons") {
    Tabs(tabs: [
      Pictured(
        label: "Home",
        selected: not icons.settings,
        press: show(false),
        picture: Packed(home),
      ),
      Pictured(
        label: "Settings",
        selected: icons.settings,
        press: show(true),
        picture: Packed(gear),
      ),
    ]) {
      if icons.settings {
        Words("Nothing to set.")
      } else {
        Words("Welcome home.")
      }
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [Press("Settings")] shows [
  "Home",
  "Settings: chosen",
  "Nothing to set.",
]
