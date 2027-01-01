---
title: Android
summary: The phone place on Android, with running an app on a phone, building an .apk and .aab, the signing key, the app's name and icon, and what happens when the phone closes the app.
---

The `phone` place turns a Lidra app into an Android app that is installed like any other. The program is the phone's own machine code, built from the same source as on a computer, and the phone's own controls draw it: there is no web page inside. Nothing in a view says that it is on a phone.

Use it for an app that people carry. A page built with [`--page`](webassembly.md) also opens in a phone's browser, and needs nothing installed. The iPhone is on [its own page](ios.md).

## Naming the place

```lidra
app Todo on phone, window "Keep a short list of things to do."
  state tasks: List<Text> = []
```

`phone` in the `on` line is a promise that the checker holds you to: an app that lists it cannot use what a phone lacks. It is also what `--on phone` and `--android` require.

| Command | What it does |
| --- | --- |
| `lidra run todo.lid --on phone` | Builds the app, puts it on the phone that is plugged in or the emulator that runs, and opens it. What the program prints shows in your terminal |
| `lidra run todo.lid --on phone --phone "Pixel 9"` | Picks one, if several are ready |
| `lidra build todo.lid --android` | Writes `todo.apk` to hand out, and `todo.aab` for Google Play |
| `lidra run todo.lid`, on Linux with `phone` first in the list | Opens the app in a window of a phone's size, 390 by 800 points, drawn with GTK 4, to be tried without a phone |

An app that does not list `phone` is refused:

```console
$ lidra run counter.lid --on phone
counter.lid:1:1: this app does not say that it runs on a phone
  app Counter "Count things, one press at a time."
  ^
  try: add phone to its layers, after on
  app Counter: Count things, one press at a time.
```

## What the machine needs

Android apps build on Linux, Windows and macOS alike.

| Needed | Where Lidra looks | If it is missing |
| --- | --- | --- |
| The Android SDK | `ANDROID_HOME`, `ANDROID_SDK_ROOT`, then `~/Android/Sdk`, `~/Library/Android/sdk` and `%LOCALAPPDATA%\Android\Sdk` | Install Android Studio, or set `ANDROID_HOME` |
| Its build tools, a platform and the NDK | Inside the SDK. `ANDROID_NDK_HOME` names another NDK | Lidra names the part and the `sdkmanager` line that adds it |
| A whole JDK, with `keytool` and `jarsigner` | The Java on the machine | Install a JDK |
| `curl`, the first time | The path | Google's Material library is fetched once, and kept |
| A phone with Android 10 or newer, with an `arm64-v8a` or `x86_64` processor | USB, with USB debugging turned on | See the messages below |

Lidra says which part is missing and how to get it:

```console
$ lidra run todo.lid --on phone
What builds an app for Android is not on this machine.
  try: install Android Studio from developer.android.com/studio, or set ANDROID_HOME to the folder of an Android SDK
```

The first build prepares Android's controls, which takes a few minutes. Later builds are quick.

### Messages about the phone

| Message | Meaning |
| --- | --- |
| `No phone is plugged in, and no emulator runs.` | Turn on USB debugging in the phone's developer options and plug it in |
| `The phone ... does not trust this computer yet.` | Unlock the phone and allow debugging over USB |
| `Several phones are ready. Say which one:` | Use one of the `--phone "..."` lines that follow |
| `There is no phone called ...` | The name after `--phone` matches none. The ready ones are listed |
| `... has ... from someone with another key` | An app of that identity is installed, signed with another key. Remove it from the phone, which takes its files with it |

Once the app is open, `lidra run` prints what the program prints, and a bug's words, until the app ends. Ctrl-C stops listening and leaves the app open on the phone. An app on a phone is given no words on the command line.

## The app's identity, name and icon

To try an app you need nothing more. `lidra run` installs it under the identity `lidra.trial.` followed by the program's name.

To hand an app out, [the project file](../packages/project-file.md) says who it is:

```lidra
project Todo
  app "com.example.todo" 1.2.0
    name "To do"
    icon "art/icon.png"
```

| Line | Means |
| --- | --- |
| `app "com.example.todo" 1.2.0` | The app's identity and its version. The identity tells your app from all others. Never change it once the app is out |
| `name "To do"` | The name under the icon. Without it, the program's name |
| `icon "art/icon.png"` | One square PNG picture, at least 1024 points wide. Lidra makes the sizes that a phone wants |

`lidra build --android` refuses a program with no `app` line, and shows the line to add:

```console
$ lidra build todo.lid --android
An app that is handed out needs an identity of its own, which never changes, and a version.
  try: in project.lid beside the program, under project Todo, the line app "com.example.todo" 1.0.0
```

The icon is checked before anything is built:

```console
$ lidra build todo.lid --android
An app's icon is a PNG picture, square and at least 1024 points wide, and art/icon.png is 64 by 64.
```

The app asks the system for no permission but those that what it uses calls for. An app whose `main` takes a `system.Network` asks for the internet, and one that does not, cannot reach it.

## Keep your key

Android takes a new version of an app only when it is signed with the same key as the one before. The first `--android` build makes a key of your own and says where it is.

After the lines `Built todo.apk` and `Built todo.aab, which Google Play takes`, the build prints the key's path and the words "Keep a copy: phones take a new version of an app only with the same key." Later builds find the key and use it without a word.

| System | Where the key is kept |
| --- | --- |
| Linux | `$XDG_DATA_HOME/lidra/android.jks`, or `~/.local/share/lidra/android.jks` |
| Windows | `%APPDATA%\lidra\android.jks` |
| macOS | `~/Library/Application Support/lidra/android.jks` |
| Anywhere | The file that `LIDRA_ANDROID_KEY` names |

:::warning
If you lose the key, nobody can install your next version over the one they have. Copy the file somewhere safe, and keep it out of the repository: the file itself is what is kept secret.
:::

## What a program can use

| | On a phone |
| --- | --- |
| Values, dates, errors, rules, tasks, queues, `system.Clock` | The same as on a computer |
| `system.Files` | A private folder of the app, and nothing else. `files.inside(".")` is that folder. It goes when the app is removed |
| `system.Network` | The phone's own network calls, so its settings and certificates count. A line held open with `connect` is not built |
| `system.Terminal` | Goes to the terminal of `lidra run`, or to the phone's log |
| `system.Programs`, serving requests, serving agents | No |
| Libraries of other languages | No |
| `Video`, `Sound`, `Drag`, `Picker`, a `Landing` that takes files, views drawn by JavaScript | No |

For an app that lists `phone`, each of these is an error that names the line:

```console
$ lidra check titles.lid
titles.lid:4:1: slugify is a JavaScript library, and an app on a phone has nothing to run it
  import slugify from js "slugify"
  ^
  app Titles: Show the web address that a title gets.
```

For every program with a `system.Screen`, the last line of `lidra check` says whether it could be built for a phone:

```console
$ lidra check todo.lid
OK: 1 app, 1 function, 3 actions, 2 views, 2 tests (2 run)
Layers: page yes. terminal yes. window yes. phone yes. native window yes.
native: yes. page: no, it does not list page (todo.lid:1). wasm: no, it has a Screen. phone: yes.
```

:::planned
C, Rust and Go libraries are designed to be sealed inside an app on a phone as they are elsewhere, and are not built for phones in Lidra 0.2.0. The checker says "is in machine code, which Lidra does not build for phones yet". JavaScript, Python and Java libraries need a helper program and are not planned for phones.
:::

## When the phone closes the app

Phones end apps to free memory, at any moment, without asking. In Lidra the person never notices, and you write nothing for it.

```text
  The person looks elsewhere --> The place writes a note: state, each view's state, each scroll's place
            |
  The phone holds the app still --(comes back)--> The app goes on
            |
  The phone needs room and ends the app --(comes back)--> The app starts, reads the note, shows the same screen
```

- **The note** holds the app's `state`, each view's own state, and the place of each scroll. It is written to the app's private folder when the app goes out of sight, and removed once read.
- **It is read only when the phone ended the app.** When the person closed the app, or a new version was installed, the app begins from `start`, as on a computer, with what it saved.
- **No secret is written.** While a field with `kind: Secret` is shown, no note is made, an earlier one is removed, and the app's picture among the open apps is blank.
- **What cannot be written is named.** `lidra check` of an app `on phone` names any state that is not plain data, and says that it is lost when the phone ends the app.
- **Jobs start again.** After the app was ended, each job that the state still lists starts, as at any start.

`save` is unchanged, and stays the way to keep what must be there tomorrow.

The step `SetAside` tests this without a phone. It writes the note, ends the app and starts it again:

```lidra
test draft_kept: doing [
  Type(into: "New task", text: "Milk"),
  SetAside,
] shows ["New task: Milk"]
```

In this app the half-typed words are a view's own state, which no `save` would have kept. The test passes because the note holds them.

:::why
Half-typed words must not vanish because the phone was short of memory. Leaving it to the author would mean it is forgotten, and Lidra already knows everything an app remembers.
:::

## What the place does by itself

| On a phone | The place |
| --- | --- |
| The back key or back swipe | Sends the `back` of the `Page` shown. With none, Android leaves the app |
| Camera cut-out, round corners, system bars | Keeps words and buttons clear of them. A page's `Fill` reaches the edge |
| Small things to press | Answer to touch in at least 48 by 48 points, though they are drawn smaller |
| `Hovered`, `Hint` | There is no hover. A long press shows a `Hint` |
| Turning the phone | The room changes, and `Narrow` and `Roomy` with it |
| A link into the app | Runs the action that `screen.run(opened: ...)` gives for it. The address begins with the last part of the app's identity, as in `todo:tasks/3` |

## Handing it out

- **`todo.apk`** installs directly on a phone whose owner allows apps from outside the store.
- **`todo.aab`** is the form that Google Play takes. Sending it to the store is done with Google's own tools and account.

Lidra's apps were tried in Android's emulator, not on a real phone yet.

## Not built

:::planned
Not in Lidra 0.2.0: keeping the field in sight while the on-screen keyboard is up, and a clean error for a network call that was cut off while the app was held still. Not designed yet: notifications, location, Bluetooth, sharing to another app, work that goes on out of sight, and buying things inside an app.
:::

## See also

- [iPhone](ios.md): what is designed for Apple's phones.
- [The system's own controls](native-window.md): the same shared part on a computer.
- [The project file](../packages/project-file.md): the `app` lines.
- [Testing a screen](../screens/testing.md): `SetAside` and the other steps.
- [Tabs, choices, dates and fields](../screens/fields.md): the right keyboard for a field.
- [Where a program runs](overview.md).
