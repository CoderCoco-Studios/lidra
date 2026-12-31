goal Pong "Show two files that import each other."

module Pong for Pong

import ping from Ping

export fn pong() -> Int { ping() }
