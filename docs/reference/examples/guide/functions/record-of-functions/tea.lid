goal Tea "Tell people what their tea costs."

module Tea for Tea

type Courier {
  name: Text
  send: fn(Text) -> Text
}

fn main(terminal: Terminal) {
  const post = Courier(
    name: "Post",
    send: fn(buyer) { "Posted to {buyer}" },
  )
  terminal.print(post.send("Ann"))
  terminal.print(post.name)
}
