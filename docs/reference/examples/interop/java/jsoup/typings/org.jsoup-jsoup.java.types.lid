typings for java "org.jsoup:jsoup"

type Jsoup
type Document
type Elements

fn Jsoup..parse(html: Text) -> Document
fn Document.title() -> Text
fn Document.select(css_query: Text) -> Elements
fn Elements.attr(attribute_key: Text) -> Text
fn Jsoup..parse_with_base_uri "parse"(html: Text, base_uri: Text) -> Document
  own "The form of parse that takes a base address."
