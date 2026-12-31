goal Receipts "A person who paid can prove it."
  rule one_each "Each payment gets one receipt."
  rule owns_up "When the post is down, the buyer is told that no receipt was sent."

module Receipts for Receipts

import Mail, connect from js "postbox" for Receipts
  access Network
  test real "This copy of postbox only counts, and sends nothing."

fn price_today() -> Decimal { 4.50 }

fn receipt(who: Text) -> Text fails JSError
  keeps one_each
{
  const post = try connect("post.example.com")
  try post.send_mail(Mail(address: who, about: "Tea, {price_today()}"))
  const count = try post.count()
  "{count} sent"
}

fn told(who: Text) -> Text
  keeps owns_up
{
  match receipt(who) {
    said => said
    JSError => "No receipt was sent. Ask at the counter."
  }
}

fn main(terminal: Terminal) { terminal.print(told("ann@example.com")) }
