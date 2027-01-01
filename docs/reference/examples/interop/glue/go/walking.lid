module Walking "Make the names in a line stand out."

import walk_dir from go "path/filepath"
  access Files

error Secret(path: Text) "{path} is not to be read"

fn main(terminal: system.Terminal) {
  match walk_dir(
    root: "tree",
    fn_: fn(path, _, _) {
      if path.ends_with("secret.txt") { fail Secret(path) }
      terminal.print(path)
    },
  ) {
    Secret(path) => terminal.print("the walk ended at {path}")
    GoError(said) => terminal.print(said)
  }
}
