module Office "Keep the paperwork of a small office."

type Loan {
  reader: Text
  made: Int
  due: Int
}

type Hold {
  reader: Text
  made: Int
  due: Int
  shelf: Text
}

fn main(terminal: system.Terminal) {
  const loan = Loan(reader: "Ann", made: 1, due: 2)
  const hold = Hold(reader: "Bo", made: 1, due: 2, shelf: "A")
  terminal.print(
    "{loan.reader} {loan.made} {loan.due} {hold.reader} {hold.made} {hold.due} {hold.shelf}",
  )
}
