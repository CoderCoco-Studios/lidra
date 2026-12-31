goal Slug "Turn a title into a short name that is safe in a web address."
  rule safe "A slug holds only small letters, digits and dashes."
  rule short "A slug is never longer than its title."

module Slug for Slug

type Title: Text "The name of a page."
  rule has_words "A title is not empty." { not value.trimmed().is_empty() }

type Page {
  title: Title
  tags: List<Text>
  views: Int
}

fn slug(title: Text) -> Text
  keeps safe, short
{
  var made = ""
  for letter in title.lowercase().characters {
    if letter.is_letter() or letter.is_digit() {
      made = "{made}{letter}"
    } else if not made.ends_with("-") {
      made = "{made}-"
    }
  }
  if made == "" { "untitled" } else { made }
}
test slug("Hello, World") == "hello-world"

fn is_safe(text: Text) -> Bool {
  text.characters.all(fn(letter) {
    letter == "-" or letter.is_digit() or letter.is_letter()
  })
}

test safe: for any title: Text { is_safe(slug(title)) }

test short: for any title: Text {
  slug(title).characters.count <= title.characters.count
}

fn address(page: Page) -> Text {
  "/{slug(page.title.value)}?views={page.views}"
}

test for any page: Page {
  not page.title.value.trimmed().is_empty()
  address(page).starts_with("/")
  page.views >= 0
}

fn main(terminal: Terminal) { terminal.print(slug("Hello, World")) }
