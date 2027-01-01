module Tea "Tell people what their tea costs."

type Courier {
  name: Text
  send: fn(Text) -> Text
}

fn main(terminal: system.Terminal) {
  const post = Courier(
    name: "Post",
    send: fn(buyer) { "Posted to {buyer}" },
  )
  terminal.print(post.send("Ann"))
  terminal.print(post.name)
}
