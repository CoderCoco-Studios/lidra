typings for js "./shelf.js"

type Shelf freed by close

fn Shelf(label: Text) -> Shelf
fn Shelf.label() -> Text
fn Shelf.put(item: Text) -> Float
fn Shelf.all() -> List<Text>
fn Shelf.take_from(other: Shelf) -> Float

fn find(shelves: List<Shelf>, label: Text) -> Option<Shelf>

fn empty_shelf "Shelf.empty"() -> Shelf
  own "A function of the class itself, which its types list under the class."

fn shelves_made "Shelf.made"() -> Int
  own "A value of the class itself."
