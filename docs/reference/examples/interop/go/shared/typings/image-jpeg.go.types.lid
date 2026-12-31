typings for go "image/jpeg"

type Image from "image"

type Options {
  quality: Int
}

fn encode(out w: Bytes, m: Image, o: Options)
