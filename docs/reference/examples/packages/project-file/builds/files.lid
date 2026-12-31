goal Files "Count the files here."

module Files for Files

fn main(terminal: Terminal, programs: Programs) fails ProgramError {
  const ran = try programs.run("ls", words: [])
  terminal.print(ran.printed)
}
