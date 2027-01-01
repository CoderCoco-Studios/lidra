module Setup "Show what Settings and Programs give."

fn greeting(settings: system.Settings) -> Text {
  const name = settings.words.first() else settings.variable(
    "USER_NAME",
  ) else "you"
  "Hello, {name}."
}
test greeting(system.Settings.mock(words: ["Ann"])) == "Hello, Ann."
test greeting(system.Settings.mock(variables: [
  "USER_NAME": "Bo",
])) == "Hello, Bo."
test greeting(system.Settings.mock()) == "Hello, you."

fn line_end(settings: system.Settings) -> Text {
  match settings.system {
    Windows => "\r\n"
    Linux | Mac | Web => "\n"
  }
}
test line_end(system.Settings.mock(system: Windows)) == "\r\n"
test line_end(system.Settings.mock()) == "\n"

fn branch(programs: system.Programs) -> Text fails ProgramError {
  const ran = try programs.run(name: "git", words: ["branch", "--show-current"])
  if ran.code == 0 { ran.printed.trimmed() } else { ran.complained.trimmed() }
}
test {
  const programs = system.Programs.mock([
    "git branch --show-current": Ran(
      code: 0,
      printed: "main\n",
      complained: "",
    ),
  ])
  branch(programs) == "main"
}
test branch(system.Programs.mock()) fails ProgramError(
  name: "git",
  why: "this mock Programs has no answer for git branch --show-current",
)

fn run(
  terminal: system.Terminal,
  settings: system.Settings,
  programs: system.Programs,
)
  fails ProgramError
{
  terminal.print(greeting(settings))
  terminal.print("{settings.words.count} words")
  if settings.variable("NO_SUCH_VARIABLE") is None {
    terminal.print("NO_SUCH_VARIABLE is not set")
  }
  if settings.system is Linux { terminal.print("on Linux") }
  const said = try programs.run(name: "echo", words: ["a b", "; ls"])
  terminal.print(said.printed.trimmed())
  const counted = try programs.run(
    name: "wc",
    words: ["-w"],
    typed: "one two three",
  )
  terminal.print(counted.printed.trimmed())
  const failed = try programs.run(name: "ls", words: ["/no/such/folder"])
  terminal.print("{failed.code}")
  terminal.print(failed.complained.trimmed())
  match programs.run("no-such-program") {
    ran => terminal.print("{ran.code}")
    ProgramError as problem => terminal.print(problem.message)
  }
  const only_echo = programs.only("echo")
  match only_echo.run("ls") {
    ran => terminal.print(ran.printed)
    ProgramError as problem => terminal.print(problem.message)
  }
  try with running = programs.start(
    name: "sh",
    words: ["-c", "echo one; sleep 1; echo two"],
  ) {
    for line in try running.lines() { terminal.print("it printed {line}") }
  }
}

fn main(
  terminal: system.Terminal,
  settings: system.Settings,
  programs: system.Programs,
)
  exits 1
{
  match run(terminal, settings, programs) {
    ProgramError as problem => system.exit(1, saying: problem.message)
  }
}
