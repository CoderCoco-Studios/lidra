goal Tags "Mark a word as a tag."

module Tags for Tags

import tag from js "./tag.js" for Tags

fn main(terminal: Terminal) fails JSError { terminal.print(try tag(7)) }
