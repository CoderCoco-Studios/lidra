module Blog "Turn the title of a post into its web address."

import slugify from js "slugify"

fn address(title: Text) -> Text fails JSError {
  const slug = try slugify(title)
  "/posts/{slug}"
}
test address("Green Tea") == "/posts/Green-Tea"

fn run(terminal: system.Terminal) fails JSError {
  terminal.print(try address("Green Tea"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
