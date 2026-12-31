goal Letters "Make the names in a line stand out."

module Walking for Letters

import walk_dir from go "path/filepath" for Letters
  access Files

error Secret(path: Text) "{path} is not to be read"

fn main(terminal: Terminal) {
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
