goal Refuses "Show when a server cannot start."

module Refuses for Refuses

fn answer(_: Request) -> Answer { Answer.text("hi") }

fn main(terminal: Terminal, net: Network) {
  match net.only("example.com").serve(port: 8081, answer) {
    NetworkError as problem => terminal.print(problem.message)
  }
  match net.serve(port: 70000, answer) {
    NetworkError as problem => terminal.print(problem.message)
  }
}
