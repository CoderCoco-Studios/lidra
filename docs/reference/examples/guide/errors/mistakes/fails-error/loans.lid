module Loans "Tell a library what each reader owes."

fn bad(problem: Error) -> Int fails Error { fail problem }

fn main(terminal: system.Terminal) { terminal.print("x") }
