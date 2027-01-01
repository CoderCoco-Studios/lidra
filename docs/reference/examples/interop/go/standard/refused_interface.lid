module RefusedInterface "Take a web address apart."

import handle, listen_and_serve from go "net/http"
  access Network

fn main(terminal: Terminal) fails GoError {
  try handle(
    pattern: "/",
    handler: fn(request) { "hello" },
  )
  try listen_and_serve(addr: ":8080")
  terminal.print("done")
}
