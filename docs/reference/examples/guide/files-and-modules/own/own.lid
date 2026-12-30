goal Own "Show that a file's own name wins over the library's."

module Own for Own

fn least(numbers: List<Int>) -> Int { numbers.first() else 0 }
test least([3, 1, 2]) == 3
