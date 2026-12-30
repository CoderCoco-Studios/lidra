typings for python "boxes.py"

type Box freed by close

fn Box(name: Text, options { room: Int }) -> Box
fn Box.put(thing: Text) -> Int
fn Box..total() -> Int
fn Box.title() -> Text
fn Box.count "__len__"() -> Int
fn Box.item "__getitem__"(value_1: Int) -> Text
fn Box.to_text "__str__"() -> Text
fn Box.room() -> Int

fn each(words: List<Text>, change: fn(Text) -> Text) -> List<Text>
