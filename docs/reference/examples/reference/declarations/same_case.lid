module SameCase "Show two cases with one name."

type Payment = Cash | Card(last4: Text) | Cash
