goal Blog "Turn the title of a post into its web address."

module Blog for Blog

import slugify from js "slugify" for Blog

fn address(title: Text) -> Text fails JSError {
  const slug = try slugify(title)
  "/posts/{slug}"
}
test address("Green Tea") == "/posts/Green-Tea"

fn main(terminal: Terminal) fails JSError {
  terminal.print(try address("Green Tea"))
}
