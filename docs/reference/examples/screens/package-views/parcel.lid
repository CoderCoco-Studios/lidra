goal Parcel "Photograph a parcel at the door, and say how large the picture is."
  rule says_why "When there is no camera, the screen says why."

app Parcel for Parcel
  state note: Text = "Waiting for the camera"
  state taken: Int = 0

import CameraView,
  Which,
  Seen,
  starts,
  takes,
  fails_to_show from lidra "codercoco-studios/camera" for Parcel
  device "camera" "People photograph the parcel at the door."

action heard(seen: Seen)
  keeps says_why
{
  note = match seen {
    Started => "Ready"
    Took(picture) => "Picture: {picture.count} bytes"
    Failed(why) => "No camera: {why}"
  }
  if seen is Took { taken += 1 }
}

view Front(parcel: Parcel) {
  Page(title: "Parcel") {
    CameraView(
      label: "Front door",
      which: BackCamera,
      tell: fn(seen) { heard(seen) },
      look: [Height(320)],
    )
    Words(parcel.note)
    Words("{parcel.taken} taken", tone: Quiet)
  }
}

fn main(screen: Screen) { screen.run(Front) }

test Front(Parcel()).read() == [
  "Parcel",
  "Front door",
  "Waiting for the camera",
  "0 taken",
]
test doing [starts(label: "Front door")] shows ["Ready"]
test doing [takes(label: "Front door", picture: "four".bytes)] shows [
  "Picture: 4 bytes",
  "1 taken",
]
test says_why: doing [fails_to_show(
  label: "Front door",
  why: "there is no camera here",
)] shows ["No camera: there is no camera here"]
