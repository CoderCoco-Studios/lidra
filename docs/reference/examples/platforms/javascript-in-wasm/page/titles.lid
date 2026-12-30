goal Titles "Show the web address that a title gets."

app Titles for Titles on page
  state title: Text = ""
  state made: Text = ""

import slugify from js "slugify" for Titles
import set_item from js "browser:localStorage" for Titles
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

fn main(screen: Screen) { screen.run(Front) }
