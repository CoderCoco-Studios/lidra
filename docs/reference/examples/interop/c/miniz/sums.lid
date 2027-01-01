module Sums "Tell whether two files hold the same bytes."
  rule crc "The CRC-32 of the text 123456789 is cbf43926."

import mz_crc32, mz_version from c "miniz"

fn crc_of(data: Bytes) -> Int fails CError { try mz_crc32(crc: 0, data) }

fn run(terminal: system.Terminal) fails CError {
  terminal.print((try mz_version()) else "?")
  const crc = try crc_of("123456789".bytes)
  terminal.print("{crc}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}

test crc: crc_of("123456789".bytes) == 3421780262
