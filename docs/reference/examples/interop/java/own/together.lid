module Together "Make tea with a Java class of our own."

import Tea from java "Tea.java"
  together

fn run(terminal: system.Terminal) fails JavaError {
  const all = try ["Assam", "Sencha"].map_together(fn(name) {
    try Tea.origin(name) else "unknown"
  })
  terminal.print(all.join(", "))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JavaError as problem => system.exit(1, saying: problem.message)
  }
}
