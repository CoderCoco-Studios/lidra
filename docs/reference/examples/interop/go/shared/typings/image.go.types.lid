typings for go "image"

type Gray
type Image

type Rectangle {
  min: ImagePoint
  max: ImagePoint
}

type ImagePoint {
  x: Int
  y: Int
}

fn new_gray(r: Rectangle) -> Gray

fn rect(x0: Int, y0: Int, x1: Int, y1: Int) -> Rectangle

fn Gray.as_image() -> Image
