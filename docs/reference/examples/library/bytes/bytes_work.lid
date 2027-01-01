module BytesWork "Show what Bytes do."

fn width(files: system.Files, name: Text) -> Option<Int>
  fails NoSuchFile, FileError
{
  try with file = files.open(name) {
    try file.go_to(16)
    const four = try file.read(4)
    four.number(at: 0, size: 4, order: Big)
  }
}

test {
  const files = system.Files.mock()
  const head = Bytes.from_hex("89504e470d0a1a0a0000000d49484452")
  files.write_bytes(
    name: "cat.png",
    bytes: head.joined(Bytes.from_number(number: 640, size: 4, order: Big)),
  )
  width(files, name: "cat.png") == Some(640)
}

fn set_score(files: system.Files, player: Int, score: Int)
  fails NoSuchFile, FileError
{
  try with file = files.edit("scores.bin") {
    try file.go_to(player * 4)
    const four = Bytes.from_number(number: score, size: 4, order: Little)
    try file.write_bytes(four)
  }
}
test {
  const files = system.Files.mock()
  files.write_bytes(
    name: "scores.bin",
    bytes: Bytes.from_list([1, 0, 0, 0, 2, 0, 0, 0]),
  )
  set_score(files, player: 1, score: 500)
  files.read_bytes("scores.bin").to_hex() == "01000000f4010000"
}

fn run(terminal: system.Terminal) fails NotText, NotBytes {
  const word = "Tea é".bytes
  terminal.print("{word.count}")
  terminal.print(word.to_hex())
  terminal.print(word.to_base64())
  terminal.print(try word.to_text())
  terminal.print(try word.take(3).to_text())
  terminal.print(word.drop(4).to_hex())
  terminal.print(try word.take(3).joined(" cup".bytes).to_text())
  terminal.print("{word[0] else 0}")
  if word[99] is None { terminal.print("no byte 99") }
  if "".bytes.is_empty() { terminal.print("empty") }
  const mark = Bytes.from_list([80, 75, 3, 4])
  terminal.print(mark.to_hex())
  terminal.print((try Bytes.from_hex("504b0304")).to_base64())
  terminal.print((try Bytes.from_base64("UEsDBA==")).to_hex())
  terminal.print(Bytes.from_number(number: 500, size: 4, order: Big).to_hex())
  terminal.print(
    Bytes.from_number(number: 500, size: 4, order: Little).to_hex(),
  )
  terminal.print(Bytes.from_number(number: -2, size: 2, order: Big).to_hex())
  const four = try Bytes.from_hex("0000fffe")
  terminal.print("{four.number(at: 0, size: 4, order: Big) else -1}")
  terminal.print("{four.number(at: 2, size: 2, order: Big) else -1}")
  terminal.print(
    "{four.number(at: 2, size: 2, order: Big, signed: true) else -1}",
  )
  terminal.print("{four.number(at: 2, size: 2, order: Little) else -1}")
  if four.number(at: 2, size: 4, order: Big) is None {
    terminal.print("not enough bytes")
  }
  terminal.print("abc".bytes.sha256().to_hex())
  terminal.print("abc".bytes.sealed_with("key".bytes).to_hex())
  if mark == Bytes.from_list([80, 75, 3, 4]) { terminal.print("equal") }
  var total = 0
  for at in 0 until mark.count { total += mark[at] else 0 }
  terminal.print("{total}")
  match Bytes.from_list([255, 254]).to_text() {
    text => terminal.print(text)
    NotText as problem => terminal.print(problem.message)
  }
  match Bytes.from_hex("xyz") {
    bytes => terminal.print(bytes.to_hex())
    NotBytes as problem => terminal.print(problem.message)
  }
  match Bytes.from_base64("not base64!") {
    bytes => terminal.print(bytes.to_hex())
    NotBytes as problem => terminal.print(problem.message)
  }
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    NotText | NotBytes as problem => system.exit(1, saying: problem.message)
  }
}
