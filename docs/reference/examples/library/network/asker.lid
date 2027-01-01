module Asker "Ask a service, and show what it says."

const home = "http://localhost:8080"

fn greeting(net: system.Network, name: Text) -> Text fails NetworkError {
  try net.get("{home}/hello/{name}")
}
test {
  const net = system.Network.mock([
    "http://localhost:8080/hello/Ann": "Hello, Ann!",
  ])
  greeting(net, name: "Ann") == "Hello, Ann!"
  net.asked().count == 1
  net.asked()
    .map(fn(request) {
      "{request.method} {request.path}"
    }) == ["GET /hello/Ann"]
}
test greeting(net: system.Network.mock(), name: "Ann") fails NetworkError(
  address: "http://localhost:8080/hello/Ann",
  status: None,
  why: "nothing answers there",
)

fn run(terminal: system.Terminal, net: system.Network, files: system.Files)
  fails NetworkError, FileError, NoSuchFile, NotText
{
  terminal.print(try greeting(net, name: "Ann"))
  const found = try net.ask(Request.to("{home}/nowhere"))
  terminal.print("{found.status} {try found.body.to_text()}")
  terminal.print(found.headers["content-type"] else "no kind")
  match net.get("{home}/nowhere") {
    text => terminal.print(text)
    NetworkError(address, status, why) => terminal.print(
      "{address} gave {status else 0}: {why}",
    )
  }
  const sent = try net.ask(Request.to(
    address: "{home}/echo",
    method: "PUT",
    headers: ["Content-Type": "application/json"],
    body: "[1, 2]".bytes,
  ))
  const method = sent.headers["x-method"] else ""
  terminal.print("{sent.status} {method} {try sent.body.to_text()}")
  match net.post(address: "{home}/echo", body: "ping") {
    text => terminal.print(text)
    NetworkError as problem => terminal.print(problem.message)
  }
  terminal.print(try net.get("{home}/search?q=green%20tea"))
  try with file = files.create("page.html") {
    try net.download(address: "{home}/page", into: file)
  }
  terminal.print(try files.read_text("page.html"))
  try files.remove("page.html")
  const local = net.only("localhost:8080")
  terminal.print(try local.get("{home}/hello/Bo"))
  match local.get("https://example.com/") {
    text => terminal.print(text)
    NetworkError as problem => terminal.print(problem.message)
  }
  match net.get("http://ann:secret@localhost:8080/") {
    text => terminal.print(text)
    NetworkError as problem => terminal.print(problem.message)
  }
  match net.get("ftp://localhost/") {
    text => terminal.print(text)
    NetworkError as problem => terminal.print(problem.message)
  }
  match net.get("http://localhost:9/") {
    text => terminal.print(text)
    NetworkError as problem => terminal.print(problem.message)
  }
}

fn main(terminal: system.Terminal, net: system.Network, files: system.Files)
  exits 1
{
  match run(terminal, net, files) {
    NetworkError | FileError | NoSuchFile | NotText as problem => system.exit(
      1,
      saying: problem.message,
    )
  }
}
