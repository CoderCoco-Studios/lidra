typings for rust "shelf.rs"

type Book

type Spot {
  x: Float
  y: Float
  label: Option<Text>
}

type Form = Empty | Circle(first: Float) | Box(wide: Float, high: Float)

type Halves {
  first: Text
  second: Text
}

fn most "MOST"() -> UInt32

fn turned(at: Spot) -> Spot

fn area(of: Form) -> Float

fn initials(text: Text) -> List<Text>

fn first_letter(text: Text) -> Option<Text>

fn halves(text: Text) -> Halves

fn later(number: UInt32) -> UInt32

fn give_up(why: Text) -> Int32

fn largest_whole(of: List<Int>) -> Int

fn Book..new(title: Text, pages: UInt32) -> Book
fn Book.title() -> Text
fn Book.add_pages(more: UInt32)
fn Book.to_text "to_string"() -> Text
fn Book.pages() -> UInt32
