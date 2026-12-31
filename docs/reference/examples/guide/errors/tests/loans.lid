goal Loans "Tell a library what each reader owes."

module Loans for Loans

error BadLine(line: Text) "Cannot read \"{line}\"."

fn read_days(line: Text) -> Int fails BadLine {
  match Int(line) {
    days => days
    NotANumber => fail BadLine(line)
  }
}
test read_days("12") == 12
test read_days("soon") fails BadLine("soon")
test read_days("later") fails BadLine
test read_days("never") == 0
