app Titles on phone "Show the web address that a title gets."
  state made: Text = ""

import slugify from js "slugify"

action make() fails JSError { made = try slugify("Hello, World") }

view Front(titles: Titles) {
  Page(title: "Titles") {
    Column(gap: Medium) {
      Button(label: "Make", press: make())
      Readout(label: "Address", words: titles.made)
    }
  }
}

fn main(screen: system.Screen) { screen.run(Front) }
