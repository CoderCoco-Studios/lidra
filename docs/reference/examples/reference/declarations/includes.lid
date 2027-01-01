module Includes "Show includes that are refused."

type Dated {
  made: Int
}

type Payment = Cash | Card(last4: Text)

type Invoice {
  include Dated
  made: Text
}

type Receipt {
  include Payment
  include Receipt
}

fn age(item: Dated) -> Int { item.made }

fn old(invoice: Invoice) -> Int { age(invoice) }
