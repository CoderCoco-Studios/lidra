module Shelf in Library

fn can_lend(readers: Int) -> Bool
  keeps Library.one_reader
{
  readers == 0
}
test Library.one_reader: not can_lend(1)
