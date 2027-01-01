goal Login "Let members in."
  rule own_password "Only a member's own password lets them in."
  rule never_tells "A refusal never shows whether an address belongs to a member."
  choice one_refusal "An unknown address and a wrong password get the same words. Lost: saying which one is wrong, which would let a stranger find out who is a member."

module Login for Login

const members = ["ann@example.com": "tulip", "bo@example.com": "maple"]

fn answer(address: Text, password: Text) -> Text
  keeps own_password, never_tells, one_refusal
{
  if members[address] == Some(password) { return "Welcome." }
  if address.is_empty() {
    "Type your email address, then your password."
  } else if not address.contains("@") {
    "{address} is not an email address. Type the whole address, such as name@example.com."
  } else if password.is_empty() {
    "Type your password after your address."
  } else {
    refusal(address)
  }
}
test answer(address: "ann@example.com", password: "tulip") == "Welcome."
test own_password: answer(
  address: "ann@example.com",
  password: "maple",
) != "Welcome."
test own_password: answer(
  address: "zed@example.com",
  password: "tulip",
) != "Welcome."
test own_password: answer(
  address: "ann@example.com",
  password: "",
) != "Welcome."
test never_tells: answer(
  address: "ann@example.com",
  password: "x",
) == refusal("ann@example.com")
test never_tells: answer(
  address: "zed@example.com",
  password: "x",
) == refusal("zed@example.com")
test never_tells: answer(address: "ann@example.com", password: "") == answer(
  address: "zed@example.com",
  password: "",
)
test one_refusal: answer(address: "ann@example.com", password: "x").replace(each: "ann", with: "zed") == answer(address: "zed@example.com", password: "x")
test answer(
  address: "",
  password: "",
) == "Type your email address, then your password."
test answer(
  address: "ann",
  password: "tulip",
) == "ann is not an email address. Type the whole address, such as name@example.com."
test answer(
  address: "ann@example.com",
  password: "",
) == "Type your password after your address."
test answer(
  address: "ann@exmaple.com",
  password: "tulip",
) == "We could not let you in. Check the spelling of ann@exmaple.com, then type your password again. Capital letters matter. If you have forgotten your password, ask the desk for a new one."

fn refusal(address: Text) -> Text
  keeps one_refusal
{
  "We could not let you in. Check the spelling of {address}, then type your password again. Capital letters matter. If you have forgotten your password, ask the desk for a new one."
}

fn main(terminal: system.Terminal, settings: system.Settings) {
  const address = settings.words.first() else ""
  const password = settings.words[1] else ""
  terminal.print(answer(address, password))
}
