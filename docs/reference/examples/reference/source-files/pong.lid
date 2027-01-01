module Pong "Show two files that import each other."

import ping from Ping

export fn pong() -> Int { ping() }
