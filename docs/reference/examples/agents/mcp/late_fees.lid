module LateFees "Tell a library what each reader owes for late books."
  rule never_negative "A book brought back early costs nothing."
  rule top_fee "One book never costs more than 5."

type Loan {
  reader: Text
  days_late: Int
  kind: Kind
}

type Kind = Book | Film(discs: Int)

error BadLine(line: Text) "Cannot read \"{line}\"."

const per_day = 0.25
const most_per_loan = 5

fn fee(loan: Loan) -> Decimal
  choice whole_days "Counts whole days. Hours lost: the desk writes only dates."
  keeps never_negative, top_fee
{
  const rate = match loan.kind {
    Book => per_day
    Film(discs) => per_day * discs
  }
  (rate * loan.days_late).within(low: 0, high: most_per_loan)
}
test never_negative: fee(Loan(reader: "Ann", days_late: -2, kind: Book)) == 0
test top_fee: fee(Loan(reader: "Ann", days_late: 90, kind: Film(2))) == 5

fn read_loan(line: Text) -> Loan fails BadLine {
  match line.split(",") {
    [reader, days] => match Int(days) {
      number => Loan(reader: reader.trimmed(), days_late: number, kind: Book)
      NotANumber => fail BadLine(line)
    }
    _ => fail BadLine(line)
  }
}
test read_loan("Ann, soon") fails BadLine("Ann, soon")

fn owed(loans: List<Loan>) -> Map<Text, Decimal> {
  var sums: Map<Text, Decimal> = [:]
  for loan in loans {
    sums[loan.reader] = (sums[loan.reader] else 0) + fee(loan)
  }
  sums
}

fn report(files: system.Files, name: Text) -> List<Text>
  fails BadLine, NoSuchFile, FileError
{
  const text = try files.read_text(name)
  const loans = try text.lines().map(read_loan)
  owed(loans).entries()
    .sorted_by(fn(entry) { entry.key })
    .map(fn(entry) { "{entry.key}: {entry.value.to_text(places: 2)}" })
}
test {
  const files = system.Files.mock(["a.csv": "Bo,4\nAnn,2\nBo,1"])
  report(files, name: "a.csv") == ["Ann: 0.50", "Bo: 1.25"]
}

fn run(
  terminal: system.Terminal,
  files: system.Files,
  settings: system.Settings,
)
  fails BadLine, NoSuchFile, FileError
{
  const name = settings.words.first() else "loans.csv"
  for line in try report(files, name) { terminal.print(line) }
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
