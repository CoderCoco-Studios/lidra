# Specs for views that a package brings

Design: [brought-design.md](brought-design.md). These take the place of LAYER-043.

## Written

- [x] **BRING-001**: The checker shall accept `import view Name(inputs) from file "path"` with a goal, take a use of it as a `View`, and give it a `look` besides its inputs.
- [x] **BRING-002**: If an `import view` has no input `label` of type `Text`, or an input that is neither data nor a function from one value of data to an `Action`, then the checker shall reject it and name the input.
- [x] **BRING-003**: If the file has no function `view`, or needs something that a page does not have, then `lidra check` shall say so and name the import.
- [x] **BRING-004**: The build shall put the file and the npm packages it imports into one file, and shall leave it out of a program that never uses the view.
- [x] **BRING-005**: An imported view shall count as substance under LAYER-020.

## Devices

- [x] **BRING-010**: The checker shall accept under an `import view` any number of `device "name" "reason"` lines, and shall reject a name that no browser has.
- [x] **BRING-011**: If a program imports a package that brings a view with a `device`, and the import does not have a `device` line with that name, then the checker shall reject it and show the line to add.
- [x] **BRING-012**: `lidra intent` shall list each device with its reason and the package that asks for it.

## Shown

- [x] **BRING-020**: The page shall run the JavaScript of each imported view in a frame of its own, with `label` as the frame's name.
- [x] **BRING-021**: The page shall refuse a frame without a `device` line every device, the page around it and what the browser stores, and shall refuse every frame the network.
- [x] **BRING-022**: The page shall let a frame with `device` lines ask for those devices and for no other.
- [x] **BRING-023**: The page shall call `show` with all inputs at first and again when one has changed, and shall send `Bytes` and `List<Float32>` as bytes and only when they changed.
- [x] **BRING-024**: When the JavaScript calls a function among its inputs with a value that fits its type, the program shall handle the action that the function gives.
- [x] **BRING-025**: If that value does not fit, or the JavaScript fails, then the page shall show the label and what was wrong in the view's place, and the program shall go on.
- [x] **BRING-026**: When an imported view is no longer shown, the page shall call `gone` and take the frame away, which turns its devices off.

## Tested

- [x] **BRING-030**: A mock screen shall run no JavaScript, and `read()` shall give an imported view as its label.
- [x] **BRING-031**: The step `Hears(label:, input:, value:)` shall read its `value` as JSON and call that function of that view with it, and shall fail when there is none or the value does not fit its type.

## The camera package

- [x] **BRING-040**: The standard library shall hold no camera and no microphone, neither as a view nor as an access of `main`. The package in `packages/camera` shall offer `CameraView(label:, which:, tell:)`.
- [x] **BRING-041**: When the person agrees, a `CameraView` shall show the camera and tell `Started`. If the person refuses, or there is no camera, or it cannot be opened, then it shall show its label and the reason in place of the camera, and tell `Failed` with the reason.
- [x] **BRING-042**: When the button in a `CameraView` is pressed, it shall tell `Took` with a JPEG as large as the camera gives, not mirrored.
- [x] **BRING-043**: When a `CameraView` is no longer shown, the camera shall be off, also when the person agrees only after that.
- [x] **BRING-044**: `which` shall be `FrontCamera` or `BackCamera`. A `CameraView` shall show the front camera mirrored, and use the camera there is where the machine has not that one.
- [x] **BRING-045**: The package shall offer the steps `starts`, `takes` and `fails_to_show`, each of which sends what a camera would.

## The animation package

- [x] **BRING-050**: The package in `packages/animation` shall offer `Animation(label:, file:, playing:, again:)`, where `file` is the `Bytes` of a Lottie file, as JSON or as a `.lottie` file with its pictures, and `playing` and `again` are true when left out.
- [x] **BRING-051**: An `Animation` shall play from its start, again and again where `again` is true and once where it is false. When `playing` turns false it shall stop where it is, and when it turns true go on from there, or from the start if it had come to its end.
- [x] **BRING-052**: While the system asks for less motion, an `Animation` shall show its last picture and not move.
- [x] **BRING-053**: If the file is no Lottie file, then the page shall show the label and say so.
- [x] **BRING-054**: An `Animation` shall run no code that the file holds.
