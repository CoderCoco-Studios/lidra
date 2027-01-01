module Status "Say whether a site answers."

fn main(terminal: Terminal, net: Network) {
  match net.get("https://example.com/") {
    NetworkError => terminal.print("no answer")
    _ => terminal.print("answered")
  }
}
