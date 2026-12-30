goal Camel "Try a name with a capital inside."

module Camel for Camel

const maxFee = 5

export fn topFee() -> Int { maxFee }
test topFee() == 5
