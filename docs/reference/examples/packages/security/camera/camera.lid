goal Camera "Show what a camera sees, and take pictures with it."
  choice off_when_gone "The camera goes off as soon as it is no longer shown. More lost: keeping it ready, which would open it faster."
  choice jpeg "A picture is a JPEG as large as the camera gives. More lost: smaller ones, which the program can make."

module Camera for Camera

export type Which = FrontCamera | BackCamera

export type Seen = Started | Took(picture: Bytes) | Failed(why: Text)

export import view CameraView(
  label: Text,
  which: Which,
  tell: fn(Seen) -> Action,
) from file "camera.js" for Camera
  device "camera" "It shows what the camera sees, and takes a picture at a press."

export fn starts(label: Text) -> Step { heard(label, what: Started) }

export fn takes(label: Text, picture: Bytes) -> Step {
  heard(label, what: Took(picture))
}

export fn fails_to_show(label: Text, why: Text) -> Step {
  heard(label, what: Failed(why))
}

fn heard(label: Text, what: Seen) -> Step {
  Hears(label, input: "tell", value: Json.write(what))
}
test heard(label: "Door", what: Started) == Hears(
  label: "Door",
  input: "tell",
  value: "\"Started\"",
)
