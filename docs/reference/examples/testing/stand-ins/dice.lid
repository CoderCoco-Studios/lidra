module Dice "Roll for a turn, and greet the player by name."
  rule in_range "A roll is from 1 to 6."

fn roll(random: system.Random) -> Int
  keeps in_range
{
  random.whole(1 to 6)
}

fn greeting(settings: system.Settings) -> Text {
  const name = settings.variable("PLAYER") else "stranger"
  match settings.words {
    ["--loud"] => "HELLO, {name.uppercase()}!"
    _ => "Hello, {name}."
  }
}

fn version(programs: system.Programs) -> Text {
  match programs.run("git", words: ["--version"]) {
    ran => ran.printed.trimmed()
    ProgramError => "no git here"
  }
}

fn play(
  terminal: system.Terminal,
  random: system.Random,
  settings: system.Settings,
) {
  terminal.print(greeting(settings))
  match terminal.ask("Roll? ") {
    Some("yes") => terminal.print("You rolled {roll(random)}.")
    _ => terminal.complain("Maybe later.")
  }
}

test in_range {
  const random = system.Random.mock(seed: 7)
  const rolls = [roll(random), roll(random), roll(random)]
  rolls.all(fn(n) { n >= 1 and n <= 6 })
  const again = system.Random.mock(seed: 7)
  rolls == [roll(again), roll(again), roll(again)]
}

test greeting(system.Settings.mock()) == "Hello, stranger."
test greeting(system.Settings.mock(
  words: ["--loud"],
  variables: ["PLAYER": "Ann"],
)) == "HELLO, ANN!"

test {
  const programs = system.Programs.mock([
    "git --version": Ran(
      code: 0,
      printed: "git version 2.43.0\n",
      complained: "",
    ),
  ])
  version(programs) == "git version 2.43.0"
  version(system.Programs.mock()) == "no git here"
}

test {
  const terminal = system.Terminal.mock(typed: ["yes"])
  play(terminal, random: system.Random.mock(), settings: system.Settings.mock())
  terminal.printed() == ["Hello, stranger.", "Roll? ", "You rolled 6."]
  terminal.complained() == []
}

test {
  const terminal = system.Terminal.mock()
  play(terminal, random: system.Random.mock(), settings: system.Settings.mock())
  terminal.complained() == ["Maybe later."]
}

fn main(
  terminal: system.Terminal,
  random: system.Random,
  settings: system.Settings,
  programs: system.Programs,
) {
  play(terminal, random, settings)
  terminal.print(version(programs))
}
