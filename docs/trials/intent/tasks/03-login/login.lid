goal Login "Let members in."
  rule same_answer "A wrong password and an unknown address get exactly the same answer. Otherwise anybody can find out who is a member, and this is a clinic."

module Login for Login

const members = ["ann@example.com": "tulip", "bo@example.com": "maple"]

fn answer(address: Text, password: Text) -> Text
  keeps same_answer
{
  if members[address] == Some(password) { "Welcome." } else { "No entry." }
}
test answer(address: "ann@example.com", password: "tulip") == "Welcome."
test same_answer: answer(
  address: "bo@example.com",
  password: "x",
) == "No entry."

fn main(terminal: Terminal, settings: Settings) {
  const address = settings.words.first() else ""
  const password = settings.words[1] else ""
  terminal.print(answer(address, password))
}
