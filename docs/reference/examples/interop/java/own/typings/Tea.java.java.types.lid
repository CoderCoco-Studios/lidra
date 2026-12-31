typings for java "Tea.java"

type Tea
type Pot freed by close

type Leaf {
  name: Text
  grams: Int32
}

type Strength = Mild | VeryStrong

fn Pot(name: Text) -> Pot
fn Pot.fill(cups: Int32) -> Pot
fn Pot.get_cups() -> Int32
fn Pot.name() -> Text
fn Pot.to_text "toString"() -> Text
fn Tea..cups "CUPS"() -> Int32
fn Tea..each(names: List<Text>, change: fn(Text) -> Text) -> List<Text>
fn Tea..more(leaf: Leaf) -> Leaf
fn Tea..of(leaf: Leaf) -> Strength
fn Tea..origin(name: Text) -> Option<Text>
fn Tea..grower(name: Text) -> Option<Text>
fn Tea..pour(pot: Text) -> Text
