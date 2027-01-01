module Loans in Fees "Say what a loan is."

export type Loan {
  reader: Text
  days_late: Int
  kind: Kind
}

export type Kind = Book | Film
