module Files "Count the files here."

fn run(terminal: system.Terminal, programs: system.Programs)
  fails ProgramError
{
  const ran = try programs.run("ls", words: [])
  terminal.print(ran.printed)
}

fn main(terminal: system.Terminal, programs: system.Programs) exits 1 {
  match run(terminal, programs) {
    ProgramError as problem => system.exit(1, saying: problem.message)
  }
}
