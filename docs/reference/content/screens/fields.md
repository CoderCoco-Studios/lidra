---
title: Tabs, choices, dates and fields
summary: Tabs, Choice, DayField and the kinds of Field, how each place draws them, what a program is given, and how tests and screen readers see them.
---

Four elements cover things that every system draws in its own way: tabs, one choice out of a list, a day from a calendar, and a field whose keyboard fits what is typed. They are ordinary [elements](elements.md). Each keeps the rule of every Lidra screen: what is chosen is the program's value, and a press or a pick sends an [action](../guide/apps.md).

| Element | For | The program gets |
| --- | --- | --- |
| [`Tabs`](#tabs) | Switching between parts of an app | The `press` action of the tab |
| [`Choice`](#one-of-a-list-choice) | One text out of a list | The option, as `Text` |
| [`DayField`](#a-day-dayfield) | A day | A `Date` |
| [`Field(kind: ...)`](#kinds-of-field) | Text of a known kind: an email address, a number, a password | The text typed, as `Text` |

They work on a page, in a window, in a terminal, on a phone and in a native window. The file `task.lid` uses all four:

```lidra
view Front(task: Task) {
  Page(title: "Task") {
    Tabs(tabs: [
      Tab(
        label: "Details",
        selected: task.place == Details,
        press: go(Details),
      ),
      Tab(
        label: "Account",
        selected: task.place == Account,
        press: go(Account),
      ),
    ]) {
      match task.place {
        Details => Column(gap: Small) {
          Choice(
            label: "Repeat",
            options: ["Never", "Daily", "Weekly"],
            chosen: task.repeat,
            change: repeats,
          )
          DayField(label: "Due", day: task.due, change: falls)
          Field(
            label: "Hours",
            text: task.hours,
            change: Some(timed),
            kind: Number,
          )
        }
        Account => Column(gap: Small) {
          Field(
            label: "Email",
            text: task.mail,
            change: Some(mailed),
            kind: Email,
          )
          Field(
            label: "Phone",
            text: task.phone,
            change: Some(phoned),
            kind: Phone,
          )
          Field(
            label: "Site",
            text: task.site,
            change: Some(sited),
            kind: WebAddress,
          )
          Field(
            label: "Password",
            text: task.secret,
            change: Some(locked),
            kind: Secret,
          )
        }
      }
    }
  }
}
```

```console
$ lidra draw task.lid --rows 9 --columns 60
  Task

  [ Details ] [ Account ]

  [ Repeat: Never ▾ ]
  Due
  ▸
  Hours
  ›
```

## How each place draws them

| Element | Page and window | Terminal | Phone |
| --- | --- | --- | --- |
| `Tabs` | A row at the top | A row of buttons at the top | A bar at the bottom |
| `Choice` | A drop-down | A menu | The phone's own picker |
| `DayField` | The browser's date field | A field that takes `2026-12-26` | The phone's calendar |
| `Field(kind: ...)` | A text box with the keyboard and the completion that fit | A text box. `Secret` shows dots | The keyboard that fits |

A [native window](../platforms/native-window.md) draws each with the system's own control.

:::why
A row of `Tile`s pinned to the bottom of a page looks like tabs and works today. A screen reader would not call them tabs, though, and each system puts tabs somewhere else. An element that says "these are tabs" lets every place do what its users expect.
:::

## Tabs

```lidra
view Tabs(tabs: List<Tab>, look: List<Trait> = [], inside: View)

type Tab = Tab(label: Text, selected: Bool, press: Action) | Pictured(label: Text, selected: Bool, press: Action, picture: Source)
```

`Tabs` draws a bar of tabs and, in its block, what the chosen tab shows.

- **Which tab is shown is the app's state**, as pages are. Each tab says whether it is `selected`, and its `press` is an action that changes that state. The block usually picks its contents with a `match` on the same state, as `task.lid` does with `task.place`.
- **Exactly one tab is selected.** None, or more than one, is a bug that lists the tabs.
- **`Tabs` holds no pages of its own.** The block is worked out for the current state only, so a [view's own state](view-state.md) inside a tab ends when another tab is shown. Keep what must survive in the app's state.
- **The keyboard.** On a page the arrow keys go from tab to tab, and Tab goes on into what the chosen one holds.

A tab with a picture is the `Pictured` case. The picture stands with the label, which is still required:

```lidra
view Front(icons: Icons) {
  Page(title: "Icons") {
    Tabs(tabs: [
      Pictured(
        label: "Home",
        selected: not icons.settings,
        press: show(false),
        picture: Packed(home),
      ),
      Pictured(
        label: "Settings",
        selected: icons.settings,
        press: show(true),
        picture: Packed(gear),
      ),
    ]) {
      if icons.settings {
        Words("Nothing to set.")
      } else {
        Words("Welcome home.")
      }
    }
  }
}
```

On Android, a bar holds five tabs. More than five stand in a row that scrolls.

`read()` gives a line for each tab, `label: chosen` for the selected one, then the contents. `Press(label)` presses a tab:

```lidra
test doing [Press("Settings")] shows [
  "Home",
  "Settings: chosen",
  "Nothing to set.",
]
```

A tab that selects two at once is caught by a test. Here the second tab's state is set without clearing the first:

```lidra
view Front(picks: Picks) {
  Page(title: "Picks") {
    Tabs(tabs: [
      Tab(label: "One", selected: true, press: all()),
      Tab(label: "Two", selected: picks.both, press: all()),
    ]) {
      Choice(
        label: "Repeat",
        options: ["Never", "Daily"],
        chosen: picks.repeat,
        change: repeats,
      )
      DayField(label: "Due", day: picks.due, change: falls)
    }
  }
}
```

```console
$ lidra check picks.lid 2>&1 | tail -6
  test doing [Press("Two")] shows ["Two: chosen"]
  ^
  Two: chosen is not on the screen
  it shows: "That did nothing, because of a mistake in the program.", "Picks", "One: chosen", "Two", "Repeat: Never", "Due:"
  a step met a bug: core.lid:2750:9: these tabs are all selected, and one is at a time: One, Two
  app Picks: Pick how often a task repeats, and when it is due.
```

## One of a list: Choice

```lidra
view Choice(label: Text, options: List<Text>, chosen: Text, change: fn(Text) -> Action, look: List<Trait> = [])
```

| Input | Meaning |
| --- | --- |
| `label` | What is chosen. Required |
| `options` | The texts to choose from, in order |
| `chosen` | The one chosen now |
| `change` | Given the option that was picked |

- **A `Choice` works on text.** The option's words are its value, so a test reads what a person reads. Where the program wants a type of its own, a function turns the text into it, with a `match`.
- **`chosen` is one of the options.** Anything else is a bug that names the label and lists the options:

```lidra
app Odd "Pick how often a task repeats."
  state repeat: Text = "Sometimes"
  state due: Option<Date> = None
```

```console
$ lidra check odd.lid
odd.lid:22:1: this test stopped before it finished
  test doing [Pick(label: "Repeat", option: "Daily")] shows ["Repeat: Daily"]
  ^
  core.lid:2741:11: Repeat holds "Sometimes", which is none of its options: Never, Daily
  app Odd: Pick how often a task repeats.
```

- **The program decides.** When the program has handled a pick and the view still gives the option from before, because the action failed or chose otherwise, the element shows the view's option again.

Use a `Choice` for a handful of fixed options. For a list of things to press that each do something different, use a [`Menu`](elements.md#menu). For two options, a [`Toggle`](elements.md#toggle) is often clearer.

## A day: DayField

```lidra
view DayField(label: Text, day: Option<Date>, change: fn(Date) -> Action, look: List<Trait> = [])
```

| Input | Meaning |
| --- | --- |
| `label` | What the day is. Required |
| `day` | The day chosen, or `None` while there is none |
| `change` | Given the `Date` that was picked |

`day` may be `None`, and `change` is only ever given a real [`Date`](../library/time.md). There is no way for a person to hand the program half a date.

A day the program refuses does not stay. In `task.lid`, `falls` fails for a day before 2027. The step changes nothing, the notice says why, and the field shows the view's day again, which is still none:

```lidra
action falls(day: Date) fails TooEarly
  keeps not_past
{
  if day < first_day { fail TooEarly }
  due = Some(day)
}
```

```lidra
test not_past: doing [Type(into: "Due", text: "2026-12-26")] shows [
  "A task cannot be due before 2027.",
  "Due:",
]
```

In a terminal the person types the day as `2026-12-26`. Words that are not a day stay in the field, and a notice shows how one is written.

## Kinds of field

```lidra
type Kind = Plain | Email | Number | Phone | WebAddress | Secret
```

`kind` on a [`Field`](elements.md#field) says what is typed, so that each place can help:

| Kind | On a page | On an Android phone |
| --- | --- | --- |
| `Plain` | An ordinary text box | The text keyboard, with a capital at the start of a sentence |
| `Email` | The keyboard for email addresses, completion from saved addresses, no automatic capitals, no spelling check | The keyboard for email addresses |
| `Number` | The keyboard with digits and a decimal point | The number keyboard, with a sign and a decimal point |
| `Phone` | The browser's field for phone numbers, with completion | The phone keyboard |
| `WebAddress` | The keyboard for web addresses, no automatic capitals, no spelling check | The keyboard for web addresses |
| `Secret` | A password field, shown as dots | A password field |

**Every kind gives text.** A `Field` of kind `Number` hands the program the text `"1.5"`, and it may hand it `"abc"` from a keyboard that has letters. The kind chooses a keyboard and does not check anything: turning text into a number, and saying what is wrong with it, is the program's work in the action. `kind: Number` with a `Slider` in mind is a mistake: use a [`Slider`](elements.md#slider) when the value is a number in a range.

:::why
A browser's own number and email fields check what is typed and hide what they reject, so the program would be given something other than what the person sees. Plain boxes with the keyboard that fits give the program exactly the text on the screen.
:::

### Secrets

A `Field` of kind `Secret` is for a password or a code.

- It is one line, whatever `lines` says.
- `read()` gives `label: hidden` when it holds something and `label:` when it is empty. A test, a screen reader and the `lines` form of a terminal learn only that.
- On a phone, nobody can take a screenshot while one is on the screen, and Lidra writes nothing down for [when the phone closes the app](../platforms/android.md).
- The program still receives the text in `change` or `done`, as for any field. Keeping it out of saved state and logs is the program's work.

```lidra
test one_place: doing [
  Press("Account"),
  Type(into: "Password", text: "pear"),
] shows ["Account: chosen", "Password: hidden"]
```

## In tests

| To | Step |
| --- | --- |
| Press a tab | `Press("Account")` |
| Choose an option | `Pick(label: "Repeat", option: "Daily")` |
| Give a day | `Type(into: "Due", text: "2027-03-01")` |
| Type into a field of any kind | `Type(into: "Hours", text: "1.5")` |

```lidra
test Front(Task()).read() == [
  "Task",
  "Details: chosen",
  "Account",
  "Repeat: Never",
  "Due:",
  "Hours:",
]
test doing [
  Pick(label: "Repeat", option: "Daily"),
  Type(into: "Due", text: "2027-03-01"),
  Type(into: "Hours", text: "1.5"),
] shows ["Repeat: Daily", "Due: 2027-03-01", "Hours: 1.5"]
```

A step that asks for what is not there fails and says what is:

```console
$ lidra check picks.lid
picks.lid:29:1: this test stopped before it finished
  test doing [Pick(label: "Repeat", option: "Hourly")] shows ["Repeat: Hourly"]
  ^
  Repeat has no option called Hourly. It has: Never, Daily
  app Picks: Pick how often a task repeats, and when it is due.
picks.lid:30:1: this test stopped before it finished
  test doing [Type(into: "Due", text: "tomorrow")] shows ["Due: tomorrow"]
  ^
  Due takes a day such as 2026-12-26, and "tomorrow" is not one
  app Picks: Pick how often a task repeats, and when it is due.
...
```

## For a screen reader or an agent

Run with `--on lines`, an app prints its screen as lines and numbers what can be used. A `Choice` and a `DayField` ask for their answer as a field does: an option, or a day. Here the answers `3`, `Daily`, `4`, `tomorrow`, `4`, `2027-03-01`, `2`, `9` and `pear` are read from standard input:

```console
$ printf '3\nDaily\n4\ntomorrow\n4\n2027-03-01\n2\n9\npear\n' | lidra run task.lid --on lines
Task
[1] Details: chosen
[2] Account
[3] Repeat: Never
[4] Due:
[5] Hours:
Type one of these: Never, Daily, Weekly.
[3] Repeat: Daily
Type a day, such as 2026-12-26.
That is not a day such as 2026-12-26.
Type a day, such as 2026-12-26.
[4] Due: 2027-03-01
Gone: [3] Repeat: Daily
Gone: [4] Due: 2027-03-01
Gone: [5] Hours:
[1] Details
[2] Account: chosen
[6] Email:
[7] Phone:
[8] Site:
[9] Password:
Type the words, or nothing to empty it.
[9] Password: hidden
```

[Terminal views](terminal-views.md#the-lines-form) describes this form in full.

## Common mistakes

| Mistake | What happens |
| --- | --- |
| A starting value for `chosen` that is not in `options` | A bug: "Repeat holds \"Sometimes\", which is none of its options: Never, Daily" |
| Two booleans for two tabs | Both can be true at once: "these tabs are all selected, and one is at a time". Keep one value that says which tab is shown |
| Expecting `kind: Number` to give a number | `change` is given `Text`. Convert it in the action |
| Expecting `kind: Email` to refuse a wrong address | Nothing is checked. Check in the action and `fail` with a message |
| Typing words into a `DayField` in a test | "Due takes a day such as 2026-12-26, and \"tomorrow\" is not one" |
| Keeping a draft in a view's state inside a tab | It is gone when another tab is shown |

:::note
Lidra 0.2.0 has no element for a time of day, a range of days, or choosing several options at once. Build them from `Field`, `DayField`, `Toggle` and `Menu`.
:::

## See also

- [Elements](elements.md#type-and-set), for `Field`, `Slider`, `Menu` and `Toggle`
- [A view's own state](view-state.md), for drafts
- [Time and dates](../library/time.md), for `Date`
- [Android](../platforms/android.md), for how a phone draws these
- [Testing a screen](testing.md), for `Pick`, `Type` and `Press`
- Next: [Terminal views](terminal-views.md)
