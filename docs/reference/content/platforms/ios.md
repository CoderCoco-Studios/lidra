---
title: iPhone
summary: Lidra 0.2.0 does not build apps for the iPhone. This page says what is designed, and what you can do today.
---

Lidra 0.2.0 does not build apps for the iPhone. No part of it is in the tool: there is no `--iphone` flag, and `lidra build todo.lid --iphone` prints the list of commands and ends with exit code 2, as it does for any flag it does not know. This page states what is designed, so that you can plan for it, and what reaches an iPhone today.

## What works today

| You want | Today |
| --- | --- |
| The app on an iPhone, with nothing installed | Build it as a page with `lidra build todo.lid --page` and put the folder on any web host. It opens in Safari 27 or newer. See [WebAssembly](webassembly.md) |
| To be ready for the iPhone app | List `phone` in the app's `on` line and build for [Android](android.md). The checker then holds the app to what a phone can show, which is the same list on both |
| To test how the app behaves when a phone ends it | The step `SetAside`, which needs no phone. See [Android](android.md#when-the-phone-closes-the-app) |

## What is designed

:::planned
Everything in this section is designed and approved, and none of it is built.
:::

An app `on phone` is meant to run on the iPhone with no change to its code. One place, `phone`, covers Android and the iPhone, because views do not differ between them, so neither does what the author promises.

| | Designed for the iPhone |
| --- | --- |
| Command | `lidra build todo.lid --iphone` writes the folder `todo_iphone`, an ordinary Xcode project, and builds it where Xcode is installed |
| Builds on | A Mac with Xcode, your own or a hosted one. The project folder can be made on any system and built on a Mac elsewhere |
| What draws | UIKit, the iPhone's own controls, with no web page inside |
| The program | Machine code, built from the same source as everywhere else |
| Oldest system | iOS 17 |
| Name and icon | The same `app` lines of [the project file](../packages/project-file.md) that Android uses |
| When the phone ends the app | The same note of state as on Android, written and read by the place |

The design names the control for each element:

| Lidra | On the iPhone |
| --- | --- |
| `Button`, `Toggle`, `Slider`, `Progress` | `UIButton`, `UISwitch`, `UISlider`, `UIProgressView` |
| `Field`, with `lines` | `UITextField`, `UITextView` |
| `Page` with `back` | A navigation bar with the back button |
| `Tabs` | `UITabBar` |
| `DayField` | `UIDatePicker` |
| `Sheet` | A sheet that is swiped down |

:::why
The phone's own controls draw the app, not Lidra's page in a web view, although a web view would have come sooner. Apple refuses apps that feel like a website, and a control from the system brings what is hard to imitate: how it feels under a finger, the keyboard's suggestions, the screen reader, and next year's look.
:::

## What Apple asks of you

These are Apple's terms, not Lidra's, and they will apply once the build exists.

| | Android | iPhone |
| --- | --- | --- |
| Builds on | Any computer | A Mac |
| To try on your own phone | Nothing more | A free Apple account. The app stops after 7 days until it is built again |
| To put it in the store | A Google Play account | Apple's developer program, 99 US dollars a year |

## What will not work there

The same things that do not work on Android: libraries of JavaScript, Python and Java, which need a helper program that an iPhone forbids, starting other programs, and serving requests. The list is on [Android](android.md#what-a-program-can-use).

## Why it is not built yet

Android came first because it builds on any machine. The iPhone needs a Mac to build and to test, and Lidra's own tests do not run on Macs at present, as [Linux, Windows and macOS](systems.md) explains. A system is promised only once its tests run there.

## See also

- [Android](android.md): the `phone` place as it is built.
- [WebAssembly](webassembly.md): a page that opens on any phone.
- [Linux, Windows and macOS](systems.md): what runs where.
- [What works today](../project/stability.md).
