module Titles "Say what a web page is called."
  rule titled "The title of a page is the text of its title element."

import Jsoup from java "org.jsoup:jsoup"

fn title(page: Text) -> Text fails JavaError {
  const document = try Jsoup.parse(html: page)
  try document.title()
}

fn run(terminal: system.Terminal) fails JavaError {
  terminal.print(try title("<html><head><title>Tea</title></head></html>"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JavaError as problem => system.exit(1, saying: problem.message)
  }
}

test titled: title("<title>Tea</title>") == "Tea"
