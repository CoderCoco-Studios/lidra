module Links "Say what a web page is called."

import Jsoup from java "org.jsoup:jsoup"

fn first_link(page: Text, base: Text) -> Text fails JavaError {
  const plain = try Jsoup.parse(html: page)
  const based = try Jsoup.parse_with_base_uri(html: page, base_uri: base)
  const links = try based.select("a")
  const address = try links.attr("abs:href")
  "{try plain.title()}: {address}"
}

fn run(terminal: system.Terminal) fails JavaError {
  terminal.print(
    try first_link(
      page: "<title>Tea</title><a href='/green'>Green</a>",
      base: "https://tea.example",
    ),
  )
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JavaError as problem => system.exit(1, saying: problem.message)
  }
}
