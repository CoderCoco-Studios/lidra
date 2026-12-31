goal Ping "Show two files that import each other."

module Ping for Ping

import pong from Pong

export fn ping() -> Int { pong() }
