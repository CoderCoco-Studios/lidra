goal Reader "Say what a web page is called."
  rule titled "The title of a page is the text of its title element."

module Titles for Reader

import Jsoup from java "org.jsoup:jsoup" for Reader

fn title(page: Text) -> Text fails JavaError {
  const document = try Jsoup.parse(html: page)
  try document.title()
}

fn main(terminal: Terminal) fails JavaError {
  terminal.print(try title("<html><head><title>Tea</title></head></html>"))
}

test titled: title("<title>Tea</title>") == "Tea"
