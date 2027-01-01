# What is in `system`

`system` is where a program gets hold of the world outside it. It is built in, so
nothing imports it. Only `main` is given access, by asking for it, and hands it on:

```
fn main(terminal: system.Terminal, files: system.Files) {
  greet(terminal)
}

fn greet(terminal: system.Terminal) {
  terminal.print("Hello!")
}
```

system.Terminal   prints and reads lines
system.Screen     shows views and takes presses
system.Files      reads and writes files
system.Network    asks other machines, and answers them
system.Clock      tells the time, and waits
system.Random     gives numbers nobody can predict
system.Settings   environment variables, and the words after the program's name
system.Programs   starts other programs
system.Agents     lets an AI application use the program

`lidra guide system.Files` shows what can be done with one. A test makes its own,
such as `system.Files.mock(["a.txt": "milk"])`.

system.exit(code: Int, saying: Text = "")   ends the whole program with an exit code

Any function can exit. It says so on its first line, with every code it can end the
program with, by itself or through a function it calls. `main` lists no errors, so it
handles each one, and this is how it ends badly:

```
fn main(terminal: system.Terminal, files: system.Files) exits 2 {
  match files.read_text("list.txt") {
    list => terminal.print(list)
    NoSuchFile => system.exit(2, saying: "There is no list yet.")
    FileError as problem => system.exit(2, saying: problem.message)
  }
}
```

A code is from 0 to 125. One worked out while running needs a range, `exits 0 to 125`.
A bug ends the program with 101. `test cents("x") exits 3` expects an exit.
