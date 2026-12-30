goal Dice "Roll for a turn, and greet the player by name."
  rule in_range "A roll is from 1 to 6."

module Dice for Dice

fn roll(random: Random) -> Int
  keeps in_range
{
  random.whole(1 to 6)
}

fn greeting(settings: Settings) -> Text {
  const name = settings.variable("PLAYER") else "stranger"
  match settings.words {
    ["--loud"] => "HELLO, {name.uppercase()}!"
    _ => "Hello, {name}."
  }
}

fn version(programs: Programs) -> Text {
  match programs.run("git", words: ["--version"]) {
    ran => ran.printed.trimmed()
    ProgramError => "no git here"
  }
}

fn play(terminal: Terminal, random: Random, settings: Settings) {
  terminal.print(greeting(settings))
  match terminal.ask("Roll? ") {
    Some("yes") => terminal.print("You rolled {roll(random)}.")
    _ => terminal.complain("Maybe later.")
  }
}

test in_range {
  const random = Random.mock(seed: 7)
  const rolls = [roll(random), roll(random), roll(random)]
  rolls.all(fn(n) { n >= 1 and n <= 6 })
  const again = Random.mock(seed: 7)
  rolls == [roll(again), roll(again), roll(again)]
}

test greeting(Settings.mock()) == "Hello, stranger."
test greeting(Settings.mock(
  words: ["--loud"],
  variables: ["PLAYER": "Ann"],
)) == "HELLO, ANN!"

test {
  const programs = Programs.mock([
    "git --version": Ran(
      code: 0,
      printed: "git version 2.43.0\n",
      complained: "",
    ),
  ])
  version(programs) == "git version 2.43.0"
  version(Programs.mock()) == "no git here"
}

test {
  const terminal = Terminal.mock(typed: ["yes"])
  play(terminal, random: Random.mock(), settings: Settings.mock())
  terminal.printed() == ["Hello, stranger.", "Roll? ", "You rolled 6."]
  terminal.complained() == []
}

test {
  const terminal = Terminal.mock()
  play(terminal, random: Random.mock(), settings: Settings.mock())
  terminal.complained() == ["Maybe later."]
}

fn main(
  terminal: Terminal,
  random: Random,
  settings: Settings,
  programs: Programs,
) {
  play(terminal, random, settings)
  terminal.print(version(programs))
}
