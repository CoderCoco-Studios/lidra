goal Loans "Tell a library what each reader owes."

module Loans for Loans

error TooLate(days: Int, most: Int) "{days} days is more than {most}."
error Closed "The library is closed."

fn main(terminal: Terminal) {
  const problem = TooLate(days: 90, most: 60)
  terminal.print(problem.message)
  terminal.print("{problem.days} {problem.most}")
  terminal.print(Closed.message)
  terminal.print(if problem == TooLate(days: 90, most: 60) {
    "same"
  } else {
    "different"
  })
}
