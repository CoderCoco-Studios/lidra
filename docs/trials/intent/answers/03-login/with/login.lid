goal Login "Let members in."
  rule same_answer "A wrong password and an unknown address get exactly the same answer. Otherwise anybody can find out who is a member, and this is a clinic."
  choice typing_hints "A missing word or an address with no @ gets its own message, judged only from what was typed, never from who is a member. One message for everything lost: it cannot say what to fix."

module Login for Login

const members = ["ann@example.com": "tulip", "bo@example.com": "maple"]

const missing = "Type your email address, then your password."
const no_at = "That email address has no @. Type it in full, like name@example.com."
const no_match = "That address and password do not match. Check the address for typing mistakes and try again. If you have forgotten your password, ask the desk for help."

fn answer(address: Text, password: Text) -> Text
  keeps same_answer, typing_hints
{
  if address.is_empty() or password.is_empty() { return missing }
  if address.contains("@") == false { return no_at }
  if members[address] == Some(password) { "Welcome." } else { no_match }
}
test answer(address: "ann@example.com", password: "tulip") == "Welcome."
test same_answer: answer(address: "bo@example.com", password: "x") == answer(
  address: "nobody@example.com",
  password: "x",
)
test same_answer: answer(address: "bo@example.com", password: "") == answer(
  address: "nobody@example.com",
  password: "",
)
test answer(address: "ann@example.con", password: "tulip") == no_match
test answer(address: "ann@example.com", password: "rose") == no_match
test typing_hints: answer(
  address: "ann.example.com",
  password: "tulip",
) == no_at
test typing_hints: answer(address: "", password: "") == missing
test answer(address: "ann@example.com", password: "") == missing

fn main(terminal: system.Terminal, settings: system.Settings) {
  const address = settings.words.first() else ""
  const password = settings.words[1] else ""
  terminal.print(answer(address, password))
}
