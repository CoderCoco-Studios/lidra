goal Sums "Tell whether two files hold the same bytes."
  rule crc "The CRC-32 of the text 123456789 is cbf43926."

module Sums for Sums

import mz_crc32, mz_version from c "miniz" for Sums

fn crc_of(data: Bytes) -> Int fails CError { try mz_crc32(crc: 0, data) }

fn main(terminal: Terminal) fails CError {
  terminal.print((try mz_version()) else "?")
  const crc = try crc_of("123456789".bytes)
  terminal.print("{crc}")
}

test crc: crc_of("123456789".bytes) == 3421780262
