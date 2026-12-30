goal Office "Keep the paperwork of a small office."
  choice apart "A loan and a hold look alike. They are kept apart: a hold has no due date in law."

module Office for Office

type Loan {
  reader: Text
  made: Int
  due: Int
}

type Hold keeps apart {
  reader: Text
  made: Int
  due: Int
  shelf: Text
}

fn main(terminal: Terminal) {
  const loan = Loan(reader: "Ann", made: 1, due: 2)
  const hold = Hold(reader: "Bo", made: 1, due: 2, shelf: "A")
  terminal.print("{loan.reader} {loan.made} {loan.due}")
  terminal.print("{hold.reader} {hold.made} {hold.due} {hold.shelf}")
}
