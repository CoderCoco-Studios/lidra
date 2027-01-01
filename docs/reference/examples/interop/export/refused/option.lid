module Option "Try what cannot cross."

export fn both(it: Option<Option<Int>>) -> Bool { it is None }
