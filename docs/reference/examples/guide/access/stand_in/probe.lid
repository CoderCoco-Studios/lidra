module Probe "Greet."

type Mail {
  send: fn(Text) -> Text fails NetworkError
}

fn real(net: system.Network) -> Mail {
  Mail(send: fn(body) {
    try net.post(address: "https://mail.example.com/send", body)
  })
}

fn tell(mail: Mail, name: Text) -> Text {
  match mail.send("Hello, {name}.") {
    _ => "Told {name}."
    NetworkError => "Could not reach {name}."
  }
}
test tell(
  mail: Mail(send: fn(_) { "ok" }),
  name: "Ann",
) == "Told Ann."

fn main(terminal: system.Terminal, net: system.Network) {
  terminal.print(tell(mail: real(net), name: "Ann"))
}
