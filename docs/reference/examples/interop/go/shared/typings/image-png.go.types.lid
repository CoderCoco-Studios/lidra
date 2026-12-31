typings for go "image/png"

type Image from "image"

fn decode(r: Bytes) -> Image

fn encode(out w: Bytes, m: Image)
