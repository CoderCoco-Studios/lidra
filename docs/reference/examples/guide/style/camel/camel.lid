module Camel "Try a name with a capital inside."

const maxFee = 5

export fn topFee() -> Int { maxFee }
test topFee() == 5
