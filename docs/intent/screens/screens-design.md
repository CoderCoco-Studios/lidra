---
prefix: VIEW
---
# Screens

Status: approved by the owner.

## Context and Design Philosophy

A `view` says what to show for some values, and a press sends an action. A view
never names what draws it: a [layer](../layers/layers-design.md) that can be
swapped does, and a test draws nothing. This design holds views, what a view
remembers, running and tests. [Looks](../looks/looks-design.md),
[motion](../motion/motion-design.md), [drawing](../drawing/drawing-design.md) and
[media](../media/media-design.md) build on it, on top of
[apps](../apps/apps-design.md), and [programs](../../programs/README.md) use them.

Whatever changes lives in one of three places:

| Place | Holds | `save` | Listed by |
|---|---|---|---|
| The app's `state` | What the program is about | Called | The app |
| A view's `state` | What only that view shows: a draft, open or closed, a round of a game | Never | The view |
| An element | What moves faster than code: a cursor, scrolling, a playhead | Never | The standard library |

## A view

```
view TaskRow(task: Task) {
  Toggle(label: "{task.title} done", on: task.done, press: flip(task.id))
  Field(
    label: "Task {task.id.value}",
    text: task.title,
    done: Some(fn(title) { rename(id: task.id, title) }),
  )
}

view Front(todo: TodoScreen) {
  Column(gap: Medium) {
    EntryBar(label: "New task", send: add)
    for task in todo.tasks keyed task.id { TaskRow(task) }
  }
}
```

- **A view's name has a capital.** Using it gives a `View`, which is not data.
- **Every line that gives a `View` is shown, in order.** `if`, `match` and `for`
  choose and repeat lines, and `const` names a value. `var`, `while`, `return`,
  `try` and `fail` belong in a function.
- **Inputs** are data, a `View`, or a function that takes data and gives data or
  an `Action`. With no access, they alone decide what shows.
- **Children.** A view whose last parameter is a `View` takes it as a block. Empty
  parentheses are left out, `Column { ... }`. Such a call is a line of its own.
- A view may list `keeps`. It cannot show itself.

`flip(task.id)` makes an `Action` and runs nothing; the element sends it when
pressed. A field hands over text, so it takes a `fn(Text) -> Action`: an action's
name, or a function value.

## What a view remembers

```
view EntryBar(label: Text, send: fn(Text) -> Action) {
  state draft: Text = ""
  action typed(words: Text) { draft = words }
  action submit() -> Action {
    const sent = send(draft)
    draft = ""
    sent
  }
  Row(gap: Small) {
    Field(label, text: draft, change: Some(typed), enter: Some(submit()))
    Button(label: "Add", press: submit(), tone: Strong)
  }
}
```

- `state` lines, then `action` lines, stand first in a view, with the words an
  app uses. Among the view's lines a state reads as a fixed value.
- A view's action changes only that view's states, and cannot fail. It may give
  back an `Action` or an `Option<Action>`, which runs in the same step: `submit`
  clears the draft and adds the task. If `add` fails, the draft stays.
- No other code sees a view's state: no other view, `jobs`, `save` or `after`.
  Typing changes `draft` alone, so nothing is saved.

**Starting values** are known while building, never an input. A copy of an input
goes stale when the input changes, React's known trap [R1]. A view that edits
keeps only the change, `state edited: Option<Text> = None`, and shows
`edited else task.title`.

**What belongs where.** It is app state if it must be there tomorrow, starts slow
work or proves a rule. The checker holds the line: only the app reaches `save`,
`jobs` and `after`. `lidra intent` lists each view's states and actions under the
app's, with the app actions each can give: one list of all that can change.

## The same one next time

A view or element is the same one as before when it comes from the same line of
the same view, under the same keys. A `for` in a view ends with `keyed` and an
`Equal` value, so focus and memory stay with the task, not its place. Two equal
keys in one loop are a bug. React goes by position without one [R2]; SwiftUI
requires one [R3].

A line that uses a view may end with `keyed` too: `Player(clip) keyed clip.id`
gives another clip fresh memory.

A view's memory ends when the view is no longer shown, and is never saved.
Scrolling a row of a long list out of sight does not end it; leaving the list
does. Compose needs a second kind for that [R4].

**Only what changed is worked out.** A view's body does not run when its inputs
and memory are the same as last time. A function value is compared by its code and
the data it holds.

## What an element owns

An element owns what changes faster than code can answer. It tells the program,
and the view's value replaces the element's only when the program has handled
everything it was told and says something different. Compose gave fields their own
text after copies fell out of step [R5].

A `Field` keeps half-typed text. It sends `change` at each letter,
`done` when the field is left or Enter is pressed, or both. A view needs its own
draft only when something else, such as a button, uses the text.

## Running

`system.Screen` is an access given to `main`. `screen.run(Front)` takes the view of the
whole app, `start` and `save` as `terminal.run` does, and `jobs` and `work`. It
ends when the window closes.

**One step, all or nothing.** A press runs its action and each action that one
gives back. Then the views and jobs are worked out. `save` is called if an action
of the app ran. Only then are app and view memory replaced and the layer told. If
any part gives back an error or meets a bug, nothing changes. An error's words
appear in a notice that assistive technology announces, until the next step.

A step can be recorded as data. `screen.run(Front, record: ...)` takes a function that
is given a `Did` for each action after its step has worked: the action's name, its
values as `Json`, and the place of its view, empty for the app's own. The app's
actions alone replay the app, and all of them replay the screen.

**Slow work.** Views and actions cannot wait. `jobs` is a function from the app's
state to the work that should be going on now, as a list of data: `[Fetch]` while
the state says `Loading`. `work` does one job with the access it was given, and
gives back an action. A job starts when it comes onto the list and is stopped when
it leaves. A late answer is dropped. A job runs once while it stays listed. `work`
may also take `tell: fn(Action)`, for a job with more to say, such as an open
connection. Each `tell` runs an action while the job goes on. `terminal.run` takes
the same two.

## Tests

`read()` gives a view's lines as a screen reader would say them: words, a button's
label, `label: value` for a field.

```
test needs_words: doing [Press("Add")] shows ["Type what there is to do first."]
```

`doing steps shows lines` runs `main` with mock access. It does each
`Press(label)`, `Type(into:, text:)`, `Enter(label)` or `Back`, lets every job
finish or wait for longer than a minute of mock time, and passes when each line
is on the screen. Steps reach a view's memory
through labels. `system.Screen.mock(steps:)` does so in a
`test { }`. Logic worth its own test goes in a function that the action calls.

## Phases

Phase 3 builds views, their memory, `keyed`, jobs and these tests, with nothing
drawn. Phase 4 adds the elements, skipping, and the first layer.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Children | A block of lines | A list of values | A list needs `if` and `for` inside it. Dart added both for Flutter [R6] |
| Mock time between steps | At most a minute | Until every job has ended | A job that goes on for ever, such as a stopwatch, could not be tested |
| State of one view | `state` and `action` in the view | All of it in the app | Every letter typed would be an action of the app, and a save |
| | | Hooks: memory made by a call in the body | Nothing lists it or names what changes it |
| A press that changes view and app | The view's action gives back an action | A list of actions on the press | One named step says both, and it is undone as one |
| Starting value | Fixed | From an input | The copy goes stale. Keeping only the change cannot |
| Slow work | Worked out from the state | Started by a view or an action | Neither waits, and a test of `jobs` needs no network |

## Open Questions & Future Decisions

### Deferred
1. Saving only what changed, or after a pause.
2. An action that needs the time of its press; a job does it today.
3. Jobs in a page, which need tasks that can wait there.

## References

- R1: https://react.dev/learn/you-might-not-need-an-effect
- R2: https://react.dev/learn/preserving-and-resetting-state
- R3: https://developer.apple.com/documentation/swiftui/foreach
- R4: https://developer.android.com/develop/ui/compose/lists
- R5: https://medium.com/androiddevelopers/effective-state-management-for-textfield-in-compose-d6e5b070fbe5
- R6: https://dart.cn/blog/announcing-dart-2-3-optimized-for-building-user-interfaces
