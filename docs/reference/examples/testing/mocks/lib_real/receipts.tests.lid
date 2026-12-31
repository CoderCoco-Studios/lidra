tests for Receipts

mock Post for js "postbox" {
  state sent: List<Mail> = []

  action Transporter.send_mail(mail: Mail) { sent = sent.add(mail) }
  action Transporter.count() -> Int { sent.count }
}

test one_each {
  const post = Post()
  swap js "postbox" with post
  receipt("ann@example.com") == "1 sent"
  post.sent == [Mail(address: "ann@example.com", about: "Tea, 4.5")]
}

test owns_up {
  const post = Post()
  swap js "postbox" with post
  post.becomes(Broken)
  told("ann@example.com") == "No receipt was sent. Ask at the counter."
  post.sent == []
}

test {
  const post = Post()
  swap js "postbox" with post
  swap price_today with fn() { 3.00 } "The real price changes every day."
  told("ann@example.com") == "1 sent"
  post.sent.map(fn(mail) { mail.about }) == ["Tea, 3"]
}

test connect("post.example.com").count() == 0
