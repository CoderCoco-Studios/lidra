goal Greeter "Answer requests with a greeting."

module Greeter for Greeter

fn answer(request: Request) -> Answer {
  match request.path {
    "/hello/{name}" => Answer.text("Hello, {name}!")
    "/page" => Answer.text(text: "<h1>Hi</h1>", kind: "text/html")
    "/search" => {
      const wanted = request.query["q"] else "nothing"
      Answer.text("You asked for {wanted}.")
    }
    "/echo" => Answer(
      status: 201,
      headers: ["x-method": request.method],
      body: request.body,
    )
    _ => Answer.none()
  }
}
test answer(Request.to("/hello/you")).body == "Hello, you!".bytes
test answer(Request.to("/nowhere")).status == 404
test answer(
  Request.to("/search?q=tea&page=2"),
).body == "You asked for tea.".bytes

fn main(terminal: Terminal, net: Network) fails NetworkError {
  terminal.print("Listening on http://localhost:8080")
  try net.serve(port: 8080, answer)
}
