goal Packs "Say how much fits in a box."

module Packs for Packs

import box_new, box_size, boxes, text_of, crash, deep from c "box.h" for Packs
import file_size from c "file.h" for Packs
  access Files

export fn words(of: Int32) -> Text fails CError { try text_of(of) }

export fn fits(size: Int32, asks: fn(Int32) -> Int32) -> Int32 fails CError {
  const it = try box_new(size)
  const has = asks(try box_size(it))
  if has > 10 { bug "It is too big." }
  if (try box_size(it)) != size { bug "The box is another." }
  has
}

export fn open() -> Int32 fails CError { try boxes() }

export fn broken() fails CError { try crash() }

export fn endless() -> Int32 fails CError { try deep(1) }

export fn size_of(name: Text) -> Int fails CError { try file_size(name) }
