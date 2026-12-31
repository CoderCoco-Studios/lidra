typings for go "stock.go"

type Shelf

type Item {
  name: Text
  count: Int
}

type SplitResult {
  name: Text
  rest: Text
}

fn new_shelf(label: Text) -> Shelf

fn split(text: Text) -> SplitResult

fn Shelf.count(name: Text) -> Option<Int>
fn Shelf.put(item: Item)
fn Shelf.to_text() -> Text
fn Shelf.take(name: Text) -> Item
fn Shelf.label() -> Text
fn Shelf.set_label(label: Text)
fn Shelf..new(label: Option<Text>) -> Shelf
fn Shelf.find(name: Text) -> Option<Shelf>
  own "It gives nil when the shelf has no such item."

fn give_up(why: Text) -> Int

fn joined(between: Text, each words: Text) -> Text
