module Loans in Library "Say when a book is due."
  choice three_weeks "Two lost: slow readers brought books back unread."

export fn days_left(since: Int) -> Int { 21 - since }
test days_left(20) == 1
