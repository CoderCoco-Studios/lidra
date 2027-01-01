---
prefix: PHONE
---
# Apps on phones

Status: approved by the owner. Built: Android, and the window to try an app in.

## Context and Design Philosophy

A Lidra app becomes an app on Android and iPhone, installed like any other. The program is the phone's own machine code, built from the same C as
everywhere else. The [system's own controls](../native/native-design.md) draw it. Three things lead:

1. **The same views.** Nothing in a view says that it is on a phone.
2. **A phone may stop an app at any moment.** The person never notices, and the author writes nothing for it.
3. **What the app asks for is said once**, in `main`, with the reason a person reads.

A page built with [`--page`](../wasm/wasm-design.md) opens in a phone's browser.

## Building one

```
app Todo on phone, window "Keep track of what is left to do."
```

```
lidra run todo.lid --on phone      builds it, puts it on the phone that is plugged in, and opens it
lidra build todo.lid --android     writes todo.apk to hand out, and todo.aab for Google Play
lidra build todo.lid --iphone      writes the folder todo_iphone, and builds it where Xcode is installed
```

| | Android | iPhone |
|---|---|---|
| Builds on | Windows, macOS, Linux | A Mac with Xcode, one's own or a hosted one |
| Needs | Android's build tools and Java | Xcode |
| To try on one's own phone | Nothing more | A free Apple account. The app stops after 7 days until it is built again [R1] |
| To hand out | Android's rules ask authors to register from 2026 on, first in some countries [R2]. Google Play has its own account | Apple's program, 99 US dollars a year [R3] |
| Oldest system | Android 10 | iOS 17 |

`todo_iphone` is an ordinary Xcode project, so that a Mac elsewhere can build and sign it. Each build writes it anew.

Where several phones are plugged in, or an emulator runs, `--on phone` lists them and `--phone "Pixel"` picks one. What the program prints, and a bug's
words, appear in the terminal that started it. A plain `lidra run` on a Linux computer opens the app in a window of a phone's size, to be tried.

## Name, icon and reasons

`project.lid` says who the app is. A window uses the same lines.

```
project Todo
  app "com.example.todo" 1.2.0
    name "To do"
    icon "art/icon.png"
    camera "To photograph what a task is about."
```

- **The first text is the app's identity** to both stores. It never changes once the app is out.
- **The icon** is one square picture of at least 1024 points. The tool makes the sizes.
- **A reason for each thing a phone asks the person about.** Where a package asks for a [device](../brought/brought-design.md), the phone will ask too, and shows this
  sentence. The check refuses a missing line, since an iPhone ends such an app, and a needless one. This comes once packages draw on phones.
- `lidra run` needs none of these lines. It tries the app as `lidra.trial.` and the program's name.

## What a program can use

| | On a phone |
|---|---|
| Values, dates, errors, tasks, queues, `system.Clock` | The same |
| `system.Files` | A private folder of the app. `files.inside(".")` is that folder. It goes when the app is removed |
| `system.Network` | Through the phone's own network calls, so its settings and certificates count |
| `system.Terminal` | Goes to the terminal of `lidra run`, or to the phone's log |
| C, Rust and Go libraries | Sealed inside, as everywhere. Not yet built for phones, and the check says so |
| JavaScript, Python and Java libraries | No. They need a helper program, which an iPhone forbids |
| Serving, other programs, MCP | No |

`lidra check` says so for every program with a `system.Screen`, and names the line:

```
native: yes. page: no, sharp needs Node (photos.lid:4). phone: no, sharp needs Node (photos.lid:4)
```

With `on phone`, that is an error.

## When the phone stops the app

```mermaid
flowchart LR
  A["The person looks elsewhere"] --> B["App is held still by the phone"]
  A --> N["Layer writes a note: state and views' memory"]
  B -->|"comes back"| C["Goes on"]
  B -->|"phone needs room"| D["App is ended"]
  D -->|"comes back"| E["Starts, reads the note, shows the same screen"]
```

- **The note** holds the app's `state`, each view's memory and the place of each scroll. All of these are data. The layer writes it when the
  app goes out of sight, in the app's private folder, and removes it once read. `lidra check` names what is no data and so is lost.
- **It is read only when the phone ended the app.** When the person closed it, or a new version was installed, the app begins from `start`, as on a computer.
- **No secret is written.** While a [secret field](../pickers/pickers-design.md) is shown, no note is made, and the app's picture among the open apps is blank.
- **Slow work.** Phones give an app a few seconds after it leaves sight, then hold it still. A call to the network that was cut off gives back its usual error when
  the app returns. After the app was ended, each job that the state still lists starts, as at any start.
- `save` is unchanged, and stays the way to keep what must be there tomorrow.

A test needs no phone. The step `SetAside` ends the app and opens it again as the phone does:

```
test draft_kept: doing [
  Type(into: "New task", text: "Milk"),
  SetAside,
] shows ["New task: Milk"]
```

## What the layer does by itself

| On a phone | The layer |
|---|---|
| Back key, back swipe, swipe from the edge | Sends the `back` of the `Page`. With none, Android leaves the app and an iPhone does nothing |
| Camera cut-out, round corners, home bar | Keeps words and buttons clear of them. A `Fill` reaches the edge |
| The keyboard on the screen | Scrolls the field into sight. What is `Pinned(Bottom)` rides on top of it |
| Turning the phone, two apps side by side | The room changes, and `Narrow` and `Roomy` with it |
| Small things to press | At least 44 points on iPhone and 48 on Android, though they are drawn smaller |
| `Hovered`, `Hint` | No hover. A long press shows a `Hint` |
| Links into the app | `screen.run(opened:)`, for addresses such as `todo:tasks/3`. The first part is the end of the app's identity |

Tabs, pickers, a date field and the right keyboard are [elements of every layer](../pickers/pickers-design.md).

## Proof

The tool's own tests run the examples in Android's emulator, and in the iPhone simulator on a hosted Mac, press the same things, and compare with what the mock screen
reads. 

## Order

1. Android, since it builds on any machine.
2. iPhone, with a hosted Mac.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| What draws | The phone's own controls | Lidra's page in a web view | It would come sooner. Apple refuses apps that feel like a website [R4], and told one author to make his web views native [R5] |
| The program | Machine code | WebAssembly in a web view | Slower, and needs iOS 27 for tasks that wait |
| Android and iPhone | One layer, `phone` | One each | Views do not differ, so neither does what the author promises |
| iPhone without a Mac | A project folder for a Mac elsewhere | Unofficial tools for Linux | They follow Apple's changes late, and signing is where that hurts |
| Ended by the phone | The layer brings everything back | Only what `save` kept | Half-typed words would vanish because the phone was short of memory, and Android asks apps to keep them [R6] |
| | | The author writes what to keep | It would be forgotten, and Lidra already knows all that an app remembers |
| Permission reasons | One line each, checked against `main` | In the code | They are words for the person, beside the app's name |

## Open Questions & Future Decisions

### Deferred
1. Notices, the person's place, Bluetooth, sharing to another app, and work that goes on out of sight.
2. Pulling a list down to refresh, and touch feedback.
3. Java libraries on Android, which has its own form of Java.
4. Buying things inside an app.
5. Sending to the stores: the publishing design.
6. `https` links that open the app, which need a file on the author's site.

## References

- R1: https://developer.apple.com/support/compare-memberships
- R2: https://developer.android.com/developer-verification/guides/faq
- R3: https://developer.apple.com/programs/whats-included/
- R4: https://developer.apple.com/app-store/review/guidelines/ (4.2)
- R5: https://developer.apple.com/forums/thread/806726
- R6: https://developer.android.com/topic/libraries/architecture/saving-states
