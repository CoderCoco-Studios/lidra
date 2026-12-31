goal Option "Try what cannot cross."

module Option for Option

export fn both(it: Option<Option<Int>>) -> Bool { it is None }
