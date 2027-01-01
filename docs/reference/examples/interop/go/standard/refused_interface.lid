module RefusedInterface "Take a web address apart."

import handle, listen_and_serve from go "net/http"
  access Network

fn run(terminal: system.Terminal) fails GoError {
  try handle(
    pattern: "/",
    handler: fn(request) { "hello" },
  )
  try listen_and_serve(addr: ":8080")
  terminal.print("done")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    GoError as problem => system.exit(1, saying: problem.message)
  }
}
