---
prefix: PICK
---
# Tabs, choices, days and kinds of field

Status: approved by the owner. Built, but for an iPhone.

## Context and Design Philosophy

Phones have four common things that Lidra has no word for: tabs, one choice out of a list, a day from a calendar, and a keyboard that fits what is typed, with hidden
passwords among them. They help on a page and in a terminal too, so they are ordinary [elements](../looks/looks-design.md), and every
[layer](../layers/layers-design.md) that draws has them. Each keeps the rule of the [screens design](../screens/screens-design.md): what is chosen is the program's value, and
a press sends an action.

## The four

```
Tabs(tabs: [
  Tab(label: "Tasks", selected: place == Tasks, press: show(Tasks)),
  Tab(label: "Settings", selected: place == Settings, press: show(Settings)),
]) {
  match place {
    Tasks => TaskList(todo)
    Settings => SettingsForm(todo)
  }
}
Choice(label: "Repeat", options: ["Never", "Daily"], chosen: task.repeat, change: repeat)
DayField(label: "Due", day: task.due, change: due)
Field(label: "Password", text: draft, change: Some(typed), kind: Secret)
```

| | Phone | Page and window | Terminal |
|---|---|---|---|
| `Tabs` | A bar at the bottom | A row at the top; at the side where `Roomy` | A row at the top |
| `Choice` | The phone's own picker | A drop-down | A menu |
| `DayField` | The phone's calendar or wheel | The browser's date field | A field that takes `2026-12-26` |
| `Field(kind:)` | The keyboard that fits: `Plain`, `Email`, `Number`, `Phone`, `WebAddress`, `Secret`. A `Secret` is hidden | The browser's field of that kind | A `Secret` shows dots |

`read()` gives `Tasks: chosen` for the tab shown, `Repeat: Daily`, `Due: 2026-12-26`, and `Password: hidden` when it holds words. Which tab is shown is
the app's state, as pages are.

- **A tab with a picture** is `Pictured(label:, selected:, press:, picture:)`. The picture stands beside its name.
- **A day is a `Date` or `None`**, and `change` is only given a `Date`. In a terminal, words that are no day stay in the field, and a notice shows how one is written.
- **What the program does not take is put back**: a day that it refuses leaves the field, and the view's day stands there again.
- **Run in lines**, an app asks for the answer to a `Choice` or a `DayField` as it does for a field: an option, or a day.
- **One tab is always chosen**, and what is chosen in a `Choice` is one of its options. Anything else is a bug that names the label.
- **A `Choice` works on text.** The option's words are its value, so a test reads what a person reads.
- **In a test**, `Press("Settings")` presses a tab, `Pick(label: "Repeat", option: "Daily")` chooses, and `Type(into: "Due", text: "2026-12-26")` gives a day.
- **More than five tabs** stand in a row that moves on Android, since its bar holds five.
- **A secret never shows** in `read()`, in what a screen reader says, or in the note a [phone](../phones/phones-design.md) keeps.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Tabs | An element with a list of `Tab` | A row of `Tile`s, pinned to the bottom | It works today, but a screen reader does not call them tabs, and each system puts tabs elsewhere |
| What `Choice` holds | Text | Any `Equal` value with a function to its words | A longer call for every use. A program can match on the text |
| The picture of a tab | A case of its own, `Pictured` | An input that may be left out | A type in Lidra has no inputs that may be left out, and most tabs have only words |
| A password | A kind of field | An element of its own | It has the same inputs as a field |

## Open Questions & Future Decisions

### Deferred
1. A time of day, a range of days, and choosing several.
2. Codes that arrive by message, and passwords from the system's store.
