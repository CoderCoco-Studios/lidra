module Greeter "Answer requests with a greeting."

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

fn run(terminal: system.Terminal, net: system.Network) fails NetworkError {
  terminal.print("Listening on http://localhost:8080")
  try net.serve(port: 8080, answer)
}

fn main(terminal: system.Terminal, net: system.Network) exits 1 {
  match run(terminal, net) {
    NetworkError as problem => system.exit(1, saying: problem.message)
  }
}
