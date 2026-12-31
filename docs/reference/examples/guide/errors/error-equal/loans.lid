goal Loans "Tell a library what each reader owes."

module Loans for Loans

error TooLate(days: Int, most: Int) "{days} days is more than {most}."

fn main(terminal: Terminal) {
  const problem = TooLate(days: 90, most: 60)
  const other = TooLate(days: 90, most: 60)
  terminal.print(if problem == other { "same" } else { "different" })
}
