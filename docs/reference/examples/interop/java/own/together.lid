module Together "Make tea with a Java class of our own."

import Tea from java "Tea.java"
  together

fn main(terminal: Terminal) fails JavaError {
  const all = try ["Assam", "Sencha"].map_together(fn(name) {
    try Tea.origin(name) else "unknown"
  })
  terminal.print(all.join(", "))
}
