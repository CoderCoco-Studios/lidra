module Holds "Show types written with the wrong number of types in angle brackets."

fn count(items: List) -> Int { items.count }

fn double(amount: Int<Text>) -> Int { amount * 2 }
