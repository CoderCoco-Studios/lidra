---
title: A view's own state
summary: How a view keeps state of its own, such as a half-typed draft, with state and action lines inside the view, and when to use it.
---

Some of what changes on a screen matters to one view only: the words half typed into a box, whether a panel is open, which row is being edited. A view keeps such things in `state` lines of its own, changed by `action` lines of its own. Nothing else in the program can see them, they are never saved, and they are gone when the view is no longer shown.

Use a view's state for what only that view shows. Use the app's state for what the program is about. [What belongs where](#what-belongs-where) gives the test.

## A draft that belongs to its box

This app keeps a guest list. The name being typed is not a guest yet, so it is state of the view that holds the field:

```lidra
goal Guests "Keep the guest list for a dinner."
  rule no_blanks "A guest without a name is not added."
  rule typing_is_free "Typing changes no guest list. Only a finished name does."

app Guests for Guests
  state names: List<Text> = []

error NoName "Give the guest a name."

action add(name: Text) fails NoName
  keeps no_blanks
{
  if name.trimmed().is_empty() { fail NoName }
  names = names.add(name.trimmed())
}

view Front(guests: Guests) {
  Page(title: "Guests") {
    Column(gap: Medium) {
      AddName(send: add)
      for name in guests.names keyed name { Words(name) }
    }
  }
}

view AddName(send: fn(Text) -> Action)
  keeps typing_is_free
{
  state draft: Text = ""
  action typed(letters: Text) { draft = letters }
  action submit() -> Action {
    const sent = send(draft)
    draft = ""
    sent
  }
  Row(gap: Small, align: Middle) {
    Field(
      label: "Name",
      text: draft,
      change: Some(typed),
      enter: Some(submit()),
    )
    Button(label: "Add", press: submit(), tone: Strong)
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [Type(into: "Name", text: "Ada"), Press("Add")] shows [
  "Ada",
  "Name:",
]
test no_blanks: doing [Type(into: "Name", text: "  "), Press("Add")] shows [
  "Give the guest a name.",
  "Name:   ",
]
test typing_is_free: doing [Type(into: "Name", text: "Ada")] shows ["Name: Ada"]
```

```console
$ lidra draw guests.lid --rows 5 --columns 40
  Guests

  Name                     [ Add ]
  ▸
```

`state` lines come first in a view's body, then `action` lines, then what the view shows. They are written with the words an app uses.

- `state draft: Text = ""` declares the state and its starting value.
- `typed` is an action of the view. The field sends it at each letter, and it changes `draft` only. No action of the app runs, so `save` is not called. That is the rule `typing_is_free`, which the view says it keeps.
- `submit` clears the draft and gives back an `Action`: the app's `add`, made by `send(draft)`. The screen runs the action given back in the same step, straight after `submit`.

Among the view's own lines a state reads as a fixed value. `text: draft` reads it, and only the view's actions give it a new value.

## One step for the view and the app

`submit` changes the view (the draft is cleared) and the app (a guest is added). Both happen in one [step](overview.md#one-step-all-or-nothing), and a step is all or nothing. If `add` fails, the draft is not cleared either. The test `no_blanks` proves it: after typing two spaces and pressing `Add`, the screen shows the error's words and the field still holds what was typed.

```lidra
test no_blanks: doing [Type(into: "Name", text: "  "), Press("Add")] shows [
  "Give the guest a name.",
  "Name:   ",
]
```

:::why
The alternative is to give a button a list of actions to run. One named action that gives back another says the whole press in one place, and the screen undoes it as one.
:::

## What a view's action may do

A view's action is narrower than an action of the app.

| A view's action | Rule |
| --- | --- |
| Changes | Only the states of its own view |
| Reads | The view's inputs and states |
| Fails | Never. It cannot list `fails` or use `try` or `fail` |
| Gives back | Nothing, an `Action`, or an `Option<Action>` |
| Access | None. It cannot be given `Files`, `Network` or any other access |

The checker enforces each row. An action of a view that tries to fail:

```lidra
view Edit(title: Text) {
  state draft: Text = ""
  action typed(words: Text) fails NoWords {
    if words.is_empty() { fail NoWords }
    draft = words
  }
  Field(label: title, text: draft, change: Some(typed))
}
```

```console
$ lidra check wrong.lid
wrong.lid:14:35: a view's action cannot fail
    action typed(words: Text) fails NoWords {
                                    ^
  goal Wrong: Show what the checker refuses.
```

Checking what was typed is the app's business. Let the app's action fail, as `add` does, and the message shows on the screen while the draft stays.

An action that changes a state of the app from inside a view:

```console
$ lidra check wrong.lid
wrong.lid:14:5: only an action of the app can change title
      title = "Eggs"
      ^
  goal Wrong: Show what the checker refuses.
```

A view's action cannot give back another action of its own view. Put what both do in a function and call it from both:

```console
$ lidra check wrong.lid
wrong.lid:16:5: show cannot give back counted, an action of its own view. Call a function from both
      counted()
      ^
  goal Wrong: Show what the checker refuses.
```

`-> Option<Action>` is for a press that sometimes has something to tell the app. In the next example `finish` gives `None` when nothing was edited.

## Starting values are fixed

A state's starting value is known while the program is built. It cannot use an input of the view:

```lidra
view Edit(title: Text) {
  state draft: Text = title
  action typed(words: Text) { draft = words }
  Field(label: "Title", text: draft, change: Some(typed), done: Some(rename))
}
```

```console
$ lidra check wrong.lid
wrong.lid:13:23: a state's starting value is known while building, so it cannot use title, which the view is given
    state draft: Text = title
                        ^
  try: state draft: Option<Text> = None, and show draft else title
  goal Wrong: Show what the checker refuses.
```

:::why
A copy of an input goes stale. The view would start with today's title, and when the title changes elsewhere the copy would still hold the old one. React documents this as a common trap of copying props into state. Lidra refuses the copy, and the message shows the form that cannot go stale.
:::

A view that edits keeps only the change. The state is an `Option` that starts as `None`, and the view shows `edited else note.words`: the edit if there is one, the input otherwise.

```lidra
view NoteRow(note: Note) {
  state edited: Option<Text> = None
  state open: Bool = false
  action show() { open = true }
  action typed(words: Text) { edited = Some(words) }
  action finish() -> Option<Action> {
    const words = edited
    edited = None
    open = false
    match words {
      Some(new) => Some(reword(id: note.id, words: new))
      None => None
    }
  }
  if open {
    Row(gap: Small) {
      Field(
        label: "Note {note.id}",
        text: edited else note.words,
        change: Some(typed),
      )
      Button(label: "Done", press: finish())
    }
  } else {
    Row(gap: Small) {
      Words(note.words)
      Button(label: "Reword", press: show())
    }
  }
}
```

Each row of the list has its own `edited` and `open`, because each comes from the same line under a different key:

```lidra
      for note in all.notes keyed note.id { NoteRow(note) }
```

## Who can see a view's state

No other code sees it: no other view, no function, `jobs`, `save` or a test with `after`. Naming a view's state or action outside its view is an unknown name. The only way in is the way a person has, through the elements. A test reaches it by label:

```lidra
test doing [
  Press("Reword"),
  Type(into: "Note 1", text: "Water the ferns"),
  Press("Done"),
] shows ["Water the ferns", "Reword"]
test doing [Press("Reword"), Press("Done")] shows ["Water the plants"]
```

`lidra intent` lists each view that has state under the app's own, with the app's actions each can give back. Together they are the list of everything that can change:

```console
$ lidra intent guests.lid
goal Guests: Keep the guest list for a dinner.
  rule no_blanks: A guest without a name is not added.
    kept by action add
    proved by the test on line 53
  rule typing_is_free: Typing changes no guest list. Only a finished name does.
    kept by view AddName
    proved by the test on line 57
app Guests
  state names: List<Text>
  action add(name: Text) keeps no_blanks
view AddName
  state draft: Text
  action typed(letters: Text)
  action submit() gives back an action of the app
Field keeps its own text and cursor
```

The last line names what an element keeps for itself. A `Field` owns the text being typed and its cursor, so a view needs a draft of its own only when something else uses the text, such as the `Add` button here. A field that reports with `done:` when it is left needs no draft at all.

## When the state ends

A view's state starts from its starting values when the view first appears and is dropped when the view is no longer shown. It is the same view as before, and keeps its state, when it comes from the same line of the same view under the same keys.

### Starting afresh with keyed

A line that uses a view may end with `keyed` and a value. Under a different key the screen treats it as another view, with fresh state. This quiz hides each answer until it is asked for:

```lidra
view Front(quiz: Quiz) {
  Page(title: "Quiz") {
    if quiz.cards[quiz.at] is Some(card) { Asked(card) keyed card.id }
    Button(label: "Next", press: next())
  }
}

view Asked(card: Card) {
  state shown: Bool = false
  action show() { shown = true }
  Words(card.question)
  if shown {
    Words(card.answer, tone: Strong)
  } else {
    Button(label: "Show the answer", press: show())
  }
}
```

`Asked(card) keyed card.id` makes each card its own view. Without the key, the second card would come from the same line and inherit `shown` from the first, with its answer already on the screen. The test that guards this:

```lidra
test doing [Press("Show the answer"), Press("Next")] shows [
  "Capital of Peru?",
  "Show the answer",
]
```

With `keyed card.id` removed, that test fails:

```console
$ lidra test quiz.lid
quiz.lid:41:1: test failed
  test doing [Press("Show the answer"), Press("Next")] shows [
  ^
  Show the answer is not on the screen
  it shows: "Quiz", "Capital of Peru?", "Lima", "Next"
...
```

## What belongs where

It is the app's state if any of these holds:

- it must be there tomorrow, so `save` has to see it
- it starts [slow work](slow-work.md), so `jobs` has to see it
- a rule of the goal is about it, so a test with `after` has to see it

Otherwise it is the view's. The checker holds the line from one side: only the app's state reaches `save`, `jobs` and `after`.

| Kept by | Examples |
| --- | --- |
| The app | The tasks of a list, the chosen page, whether data is loading, a setting |
| A view | A half-typed draft, an open or closed panel, the row being edited, a round of a small game |
| An element | The cursor in a field, how far a list has scrolled, the position of a film |

## Common mistakes

| Mistake | Message |
| --- | --- |
| `state` after a line that shows | `a view's state goes at the top of the view, before what it shows` |
| A starting value from an input | `a state's starting value is known while building, so it cannot use title, which the view is given` |
| Giving a state a new value among the view's lines | `only an action of Front can change open` |
| A result that is not an action | `a view's action gives back an Action or an Option<Action>, and nothing else` |

## See also

- Next: [Slow work: jobs](slow-work.md)
- [Views](views.md)
- [Apps: state and actions](../guide/apps.md)
- [Apps, actions and views](../reference/apps-and-views.md) in the language reference
- [Tabs, choices, dates and fields](fields.md)
