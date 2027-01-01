module WrongFact "Show what a test line that is not true reports."

test [3, 1, 2].sorted() == [3, 2, 1]
