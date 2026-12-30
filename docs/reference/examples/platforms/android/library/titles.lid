goal Titles "Show the web address that a title gets."

app Titles for Titles on phone
  state made: Text = ""

import slugify from js "slugify" for Titles

action make() fails JSError { made = try slugify("Hello, World") }

view Front(titles: Titles) {
  Page(title: "Titles") {
    Column(gap: Medium) {
      Button(label: "Make", press: make())
      Readout(label: "Address", words: titles.made)
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }
