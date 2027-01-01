module Status "Say whether a site answers."

fn main(terminal: system.Terminal, net: system.Network) {
  match net.get("https://example.com/") {
    NetworkError => terminal.print("no answer")
    _ => terminal.print("answered")
  }
}
