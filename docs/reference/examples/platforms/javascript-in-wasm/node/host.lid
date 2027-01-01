app Host on page "Say what this machine is called."
  state name: Text = ""

import hostname from js "node:os"

action ask() fails JSError { name = try hostname() }

view Front(host: Host) {
  Page(title: "Host") {
    Column(gap: Medium) {
      Button(label: "Ask", press: ask())
      Readout(label: "Name", words: host.name)
    }
  }
}

fn main(screen: system.Screen) { screen.run(Front) }
