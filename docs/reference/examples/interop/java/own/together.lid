goal Kitchen "Make tea with a Java class of our own."

module Together for Kitchen

import Tea from java "Tea.java" for Kitchen
  together

fn main(terminal: Terminal) fails JavaError {
  const all = try ["Assam", "Sencha"].map_together(fn(name) {
    try Tea.origin(name) else "unknown"
  })
  terminal.print(all.join(", "))
}
