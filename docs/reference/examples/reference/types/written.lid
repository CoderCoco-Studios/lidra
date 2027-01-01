module Written "Show a call that writes its types."

fn first<T>(items: List<T>) -> Option<T> { items[0] }
test first<Int>([1]) == Some(1)
