goal Status "Say whether a site answers."

module Status for Status

fn main(terminal: Terminal, net: Network) {
  match net.get("https://example.com/") {
    NetworkError => terminal.print("no answer")
    _ => terminal.print("answered")
  }
}
