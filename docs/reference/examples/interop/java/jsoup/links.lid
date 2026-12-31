goal Reader "Say what a web page is called."

module Links for Reader

import Jsoup from java "org.jsoup:jsoup" for Reader

fn first_link(page: Text, base: Text) -> Text fails JavaError {
  const plain = try Jsoup.parse(html: page)
  const based = try Jsoup.parse_with_base_uri(html: page, base_uri: base)
  const links = try based.select("a")
  const address = try links.attr("abs:href")
  "{try plain.title()}: {address}"
}

fn main(terminal: Terminal) fails JavaError {
  terminal.print(
    try first_link(
      page: "<title>Tea</title><a href='/green'>Green</a>",
      base: "https://tea.example",
    ),
  )
}
