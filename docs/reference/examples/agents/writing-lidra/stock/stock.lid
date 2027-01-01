module Stock "Tell a tea shop what to order again, so that no shelf stays empty."
  rule never_negative "An order is never for fewer than 0 boxes."
  rule full_boxes "Tea is ordered in whole boxes of 12."

type Tea {
  name: Text
  left: Int
  kind: Kind
}

type Kind = Loose | Bags(in_a_pack: Int)

error BadLine(line: Text) "Cannot read \"{line}\"."

const box = 12
const wanted = 30

fn boxes(tea: Tea) -> Int
  choice round_up "A part of a box is ordered as a whole one. Rounding down lost: the shelf would run empty."
  keeps never_negative, full_boxes
{
  const missing = most(a: wanted - tea.left, b: 0)
  (missing + box - 1).quotient(box)
}
test never_negative: boxes(Tea(name: "Assam", left: 90, kind: Loose)) == 0
test full_boxes: boxes(Tea(name: "Assam", left: 29, kind: Loose)) == 1
test round_up: boxes(Tea(name: "Assam", left: 5, kind: Bags(20))) == 3

fn read_tea(line: Text) -> Tea fails BadLine {
  match line.split(",") {
    [name, left] => match Int(left.trimmed()) {
      count => Tea(name: name.trimmed(), left: count, kind: Loose)
      NotANumber => fail BadLine(line)
    }
    _ => fail BadLine(line)
  }
}
test read_tea("Assam, 5") == Tea(name: "Assam", left: 5, kind: Loose)
test read_tea("Assam") fails BadLine("Assam")

fn orders(files: system.Files, name: Text) -> List<Text>
  fails BadLine, NoSuchFile, FileError
{
  const text = try files.read_text(name)
  const teas = try text.lines().map(read_tea)
  teas.filter(fn(tea) { boxes(tea) > 0 })
    .map(fn(tea) { "{tea.name}: {boxes(tea)}" })
}
test {
  const files = system.Files.mock(["shelf.csv": "Assam, 5\nSencha, 40"])
  orders(files, name: "shelf.csv") == ["Assam: 3"]
}

fn run(
  terminal: system.Terminal,
  files: system.Files,
  settings: system.Settings,
)
  fails BadLine, NoSuchFile, FileError
{
  const name = settings.words.first() else "shelf.csv"
  for line in try orders(files, name) { terminal.print(line) }
}

fn main(
  terminal: system.Terminal,
  files: system.Files,
  settings: system.Settings,
)
  exits 1
{
  match run(terminal, files, settings) {
    BadLine | NoSuchFile | FileError as problem => system.exit(
      1,
      saying: problem.message,
    )
  }
}
