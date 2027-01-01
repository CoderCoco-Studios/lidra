app Titles on page "Show the web address that a title gets."
  state title: Text = ""
  state made: Text = ""

import slugify from js "slugify"
import set_item from js "browser:localStorage"
  access Browser

action typed(words: Text) { title = words }

action make() fails JSError {
  made = try slugify(title)
  try set_item(key: "last", value: made)
}

view Front(titles: Titles) {
  Page(title: "Titles") {
    Column(gap: Medium) {
      Field(label: "Title", text: titles.title, change: Some(typed))
      Button(label: "Make", press: make())
      Readout(label: "Address", words: titles.made)
    }
  }
}

fn main(screen: system.Screen) { screen.run(Front) }
