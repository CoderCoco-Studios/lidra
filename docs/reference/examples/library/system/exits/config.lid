goal Config "Read the settings of an app."

module Config for Config

fn read_config(files: system.Files) -> Text exits 2 {
  match files.read_text("app.txt") {
    text => text
    NoSuchFile | FileError => {
      system.exit(2, saying: "There are no settings.")
    }
  }
}
test read_config(system.Files.mock(["app.txt": "dark"])) == "dark"
test read_config(system.Files.mock([:])) exits 2

fn main(terminal: system.Terminal, files: system.Files) exits 2 {
  terminal.print(read_config(files))
}
