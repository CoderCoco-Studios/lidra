goal Host "Say what this machine is called."

app Host for Host on page
  state name: Text = ""

import hostname from js "node:os" for Host

action ask() fails JSError { name = try hostname() }

view Front(host: Host) {
  Page(title: "Host") {
    Column(gap: Medium) {
      Button(label: "Ask", press: ask())
      Readout(label: "Name", words: host.name)
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }
