module NewId "Print a name that nobody else will make."

fn main(terminal: Terminal, random: Random) { terminal.print(random.id()) }
