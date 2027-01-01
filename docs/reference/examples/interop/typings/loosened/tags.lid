module Tags "Mark a word as a tag."

import tag from js "./tag.js"

fn main(terminal: Terminal) fails JSError { terminal.print(try tag(7)) }
