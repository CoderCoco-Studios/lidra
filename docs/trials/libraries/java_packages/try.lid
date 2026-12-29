goal Try "Call well-known Java libraries as they are published."
module Try for Try

import Jsoup from java "org.jsoup:jsoup" for Try
import Gson, JsonParser from java "com.google.code.gson:gson" for Try
import StringUtils from java "org.apache.commons:commons-lang3" for Try
import Splitter, Lists from java "com.google.guava:guava" for Try
import Parser, HtmlRenderer from java "org.commonmark:commonmark" for Try
import ObjectMapper from java "com.fasterxml.jackson.core:jackson-databind" for Try
import Yaml from java "org.yaml:snakeyaml" for Try
import Caffeine from java "com.github.ben-manes.caffeine:caffeine" for Try
import ByteString from java "com.squareup.okio:okio" for Try
import DriverManager from java "java.sql" for Try
import OkHttpClient, RequestBuilder from java "com.squareup.okhttp3:okhttp-jvm" for Try
import XSSFWorkbook from java "org.apache.poi:poi-ooxml" for Try
import QRCodeWriter, BarcodeFormat from java "com.google.zxing:core" for Try
import ByteArrayOutputStream from java "java.io" for Try

fn web_pages_and_json(terminal: Terminal) fails JavaError {
  const page = try Jsoup.parse(
    "<title>Hi</title><p class=a>One <a href=/x>two</a></p><p>Three</p>",
  )
  terminal.print(try page.title())
  for it in try page.select("p").items() { terminal.print(try it.text()) }
  if try page.select_first("a") is Some(link) {
    terminal.print(try link.attr("href"))
  }
  terminal.print(try StringUtils.capitalize("lidra"))
  terminal.print(try StringUtils.reverse("lidra"))
  const tree = try JsonParser.parse_string("[1, 2]")
  terminal.print("{try tree.get_as_json_array().size()}")
  terminal.print(try Gson().to_json(["a": 1]))
}

fn tables_and_text(terminal: Terminal) fails JavaError {
  const parts = try Splitter.on(",").trim_results().split_to_list("a, b")
  terminal.print(parts.join("|"))
  terminal.print("{(try Lists.partition(list: [1, 2, 3], size: 2)).count}")
  const parser = try Parser.builder().build()
  const html = try HtmlRenderer.builder().build().render(parser.parse("# Hi *you*"))
  terminal.print(html)
  const node = try ObjectMapper().read_tree("\{\"a\": \{\"b\": 5\}\}")
  const five = try node.at("/a/b").as_int()
  terminal.print("{five}")
  terminal.print(try Yaml().dump(["x": [1, 2]]))
  const cache = try Caffeine.new_builder().maximum_size(10).build()
  try cache.put(key: "k", value: "v")
  terminal.print("{try cache.estimated_size()}")
  const connection = try DriverManager.get_connection("jdbc:sqlite::memory:")
  const statement = try connection.create_statement()
  const done = try statement.execute("create table t (n integer, name text)")
  if done { terminal.print("odd") }
  const rows = try statement.execute_query("select 41 + 1 as n, 'zoe' as name")
  if try rows.next() {
    const n = try rows.get_int("n")
    const name = try rows.get_string("name")
    terminal.print("{n} {name}")
  }
  terminal.print(try ByteString.encode_utf8("abc").sha256().hex())
}

fn sheets_and_requests(terminal: Terminal) fails JavaError {
  const book = try XSSFWorkbook()
  const sheet = try book.create_sheet("Prices")
  try sheet.create_row(0).create_cell(0).set_cell_value("tea")
  try sheet.create_row(1).create_cell(0).set_cell_value("x")
  const cell = try book.get_sheet_at(0).get_row(1).get_cell(0).get_string_cell_value()
  terminal.print("{cell} {try sheet.get_last_row_num()}")
  const out = try ByteArrayOutputStream()
  try book.write(out)
  const bytes = try out.to_byte_array()
  if bytes.count > 1000 { terminal.print("big") }
  const code = try QRCodeWriter().encode(contents: "lidra", format: QrCode, width: 21, height: 21)
  terminal.print("{try code.get_width()}")
  const client = try OkHttpClient()
  const request = try RequestBuilder().url("https://repo1.maven.org/maven2/").build()
  const answer = try client.new_call(request).execute()
  terminal.print("{try answer.code()}")
}

fn main(terminal: Terminal) fails JavaError {
  try web_pages_and_json(terminal)
  try tables_and_text(terminal)
  try sheets_and_requests(terminal)
}
