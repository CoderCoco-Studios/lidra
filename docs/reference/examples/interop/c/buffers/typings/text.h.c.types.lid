typings for c "text.h"

type Point {
  x: Float
  y: Float
}

fn shout(text: Text) -> Text freed by free

fn checksum(data: Bytes, size = data.count) -> UInt32

fn greeting(out into: Bytes, c_room = room)

fn mirrored(at: Point) -> Point

fn raised(from: Int32) -> Int32
