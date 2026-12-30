goal NewId "Print a name that nobody else will make."

module NewId for NewId

fn main(terminal: Terminal, random: Random) { terminal.print(random.id()) }
