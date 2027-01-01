module Files "Count the files here."

fn main(terminal: Terminal, programs: Programs) fails ProgramError {
  const ran = try programs.run("ls", words: [])
  terminal.print(ran.printed)
}
