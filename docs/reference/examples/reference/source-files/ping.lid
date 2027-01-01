module Ping "Show two files that import each other."

import pong from Pong

export fn ping() -> Int { pong() }
