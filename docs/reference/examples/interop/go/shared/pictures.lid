module Pictures "Turn one kind of picture into another."

import new_gray, rect from go "image"
import decode, encode as to_png from go "image/png"
import encode, Options from go "image/jpeg"

fn to_jpeg(png: Bytes) -> Bytes fails GoError {
  const picture = try decode(png)
  try encode(m: picture, o: Options(quality: 80))
}

fn run(terminal: system.Terminal) fails GoError {
  const blank = try new_gray(rect(x0: 0, y0: 0, x1: 4, y1: 4))
  const png = try to_png(m: blank.as_image())
  const jpeg = try to_jpeg(png)
  terminal.print("{png.count} bytes of PNG, {jpeg.count} bytes of JPEG")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    GoError as problem => system.exit(1, saying: problem.message)
  }
}
