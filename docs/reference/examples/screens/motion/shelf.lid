goal Shelf "Keep a short list of books and open one."
  rule one_open "At most one book is open."

app Shelf for Shelf
  state books: List<Text> = ["Dune", "Emma", "Ulysses"]
  state open: Option<Text> = None

action show(name: Text)
  keeps one_open
{
  open = Some(name)
}

action close() { open = None }

action drop(name: Text) {
  books = books.filter(fn(book) { book != name })
}

action turn() { books = books.reversed() }

const row_look = [
  Fill(Panel),
  Pad(Small),
  Corner(8),
  Moves(Spring(bounce: 0.2)),
  Entering([Fade(0), Shift(across: -24, down: 0)]),
  Leaving([Fade(0), Shift(across: 24, down: 0)]),
  Calm([Moves(Timed(over: 150.milliseconds, curve: Linear))]),
]

view Front(shelf: Shelf) {
  match shelf.open {
    None => Page(title: "Shelf") {
      Column(gap: Small) {
        for name in shelf.books keyed name {
          Row(gap: Small, align: Middle, look: row_look) {
            Tile(
              label: name,
              press: show(name),
              look: [Same("cover-{name}"), Width(80), Height(40)],
            ) {
              Words(name)
            }
            Button(label: "Remove {name}", press: drop(name), tone: Quiet)
          }
        }
        Button(label: "Reverse", press: turn())
      }
    }
    Some(name) => Page(title: name, back: Some(close())) {
      Stack(look: [
        Same("cover-{name}"),
        Width(220),
        Height(120),
        Fill(Panel),
      ]) {
        Words(name)
      }
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [Press("Remove Emma")] shows ["Dune", "Ulysses"]
test {
  const screen = Screen.mock(steps: [Press("Remove Emma")])
  screen.run(Front)
  not screen.read().contains("Emma")
}
test doing [Press("Reverse")] shows ["Ulysses", "Emma", "Dune"]
test one_open: doing [Press("Dune")] shows ["Dune"]
