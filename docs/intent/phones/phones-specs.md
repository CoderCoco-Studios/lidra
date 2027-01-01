# Apps on phones: specs

Design: [phones-design.md](phones-design.md). `[x]` implemented, `[ ]` to do, `[D]` deferred.

## Building

- [x] **PHONE-001**: The checker shall accept `phone` among the layers after `on`.
- [x] **PHONE-002**: When `lidra build` is given `--android`, the tool shall write an `.apk` that installs and an `.aab` for Google Play, with the program as machine code.
- [ ] **PHONE-003**: When `lidra build` is given `--iphone`, the tool shall write an Xcode project that builds with no change, and where Xcode is installed shall build it.
- [x] **PHONE-004**: When `lidra run` is given `--on phone`, the tool shall build the app, put it on the phone that is plugged in or the emulator that runs, open it, and print what the program prints.
- [x] **PHONE-005**: If there are several phones and no `--phone`, then the tool shall list them and end with code 2.
- [x] **PHONE-006**: If what the build needs is missing, then the tool shall say what, and how to get it.
- [x] **PHONE-007**: `lidra check` of a program whose `main` asks for a `system.Screen` shall say whether it can be built for a phone, naming each line that rules it out.
- [x] **PHONE-008**: If an app `on phone` can reach a JavaScript, Python or Java library, `system.Programs`, or serving, then the checker shall reject it and name the line.
- [x] **PHONE-009**: When an app `on phone` is run on a Linux computer and no phone is asked for, the tool shall open it in a window of a phone's size, drawn with GTK 4, to be tried.

## Name, icon and reasons

- [x] **PHONE-010**: `project.lid` shall take one `app` line with an identity and a version, and under it `name` and `icon`.
- [x] **PHONE-046**: If the picture for `icon` cannot be read, is no PNG, is not square or is under 1024 points wide, then building or running the app for a phone shall stop and say so with its size.
- [x] **PHONE-011**: If `project.lid` has no `app` line, then `lidra build --android` shall refuse and show the line to add, and `lidra run` shall use the identity `lidra.trial.` with the program's name.
- [D] **PHONE-012**: `project.lid` shall take a reason under `app` for each device that a phone asks the person about. If a package asks for a device and its reason is missing, or a reason stands for a device that nothing asks for, then the checker shall reject it.
- [x] **PHONE-013**: The app shall ask the system for no permission but those that what it uses calls for.

## What it can use

- [x] **PHONE-020**: On a phone, `system.Files` shall reach a private folder of the app and nothing else.
- [x] **PHONE-021**: On a phone, `system.Network` shall use the system's own network calls and give the same results and errors as on a computer.
- [x] **PHONE-022**: Values, errors, rules, limits and tasks shall be the same as in a program on a computer.

## When the phone stops the app

- [x] **PHONE-030**: When an app goes out of sight, the layer shall write its state, each view's memory and each scroll's place to the app's private folder.
- [x] **PHONE-031**: When an app starts after the system ended it, `screen.run` shall take the state, memory and places from that note in place of their starting values, and shall remove the note.
- [x] **PHONE-032**: If the person closed the app, the program differs from the one that wrote the note, or the note cannot be read, then `screen.run` shall begin from `start` and remove the note.
- [x] **PHONE-033**: While a `Field` with `kind: Secret` is shown, the layer shall write no note, shall remove an earlier one, and shall keep the screen out of the system's picture of the app.
- [x] **PHONE-034**: If the app's state or a view's memory can hold a value that is not data that can be written, then `lidra check` of an app `on phone` shall name it and say that it is lost when the phone ends the app.
- [ ] **PHONE-035**: If a network call is cut off while the app is held still, then the call shall give back its usual error when the app goes on.
- [x] **PHONE-036**: The step `SetAside` shall write the note, end the app and start it again as PHONE-031 says.

## What the layer does

- [x] **PHONE-040**: When the person asks a phone to go back, the layer shall send the `back` of the `Page` shown; where it has none, an Android phone shall leave the app.
- [x] **PHONE-041**: The layer shall keep words and what can be pressed clear of the cut-out, corners and system bars, and shall let a page's `Fill` reach the edges.
- [ ] **PHONE-042**: While the keyboard is on the screen, the layer shall keep the field that has it in sight, and what is `Pinned(Bottom)` above the keyboard.
- [x] **PHONE-043**: What can be pressed shall answer to touch in at least 44 by 44 points on iPhone and 48 by 48 on Android.
- [x] **PHONE-044**: On a phone, `Hovered` shall never hold, and a long press shall show a `Hint`.
- [x] **PHONE-045**: When a link of the app's own kind is opened, the app shall open and run the action of `opened` for it.
