# Screens specs

Design: [screens-design.md](screens-design.md). "Reject" means report a problem
and not run the program. VIEW-001 to VIEW-079 and VIEW-100 to VIEW-118 are in
phase 3, where a screen is a mock one. VIEW-056, VIEW-058,
VIEW-088 and VIEW-089 are in phase 4, and VIEW-113 is in phase 10.
The specs of [layers](../layers/layers-specs.md) and
[looks](../looks/looks-specs.md) cover what is drawn.

## Views

- [x] **VIEW-001**: The checker shall accept `view Name(inputs) { body }` wherever a function may stand in a file, with an optional `keeps` list on an indented line before its `{`, and with `export` before it.
- [x] **VIEW-002**: If a view's name does not start with a capital, or a view has a result type, a `fails` list or no body, then the checker shall reject it.
- [x] **VIEW-003**: If an input of a view is not data, a `View`, or a function type that takes data, gives data or an `Action`, and lists no errors, then the checker shall reject it and name the input.
- [x] **VIEW-004**: The checker shall take a view used with its values to give a `View`, with the names EXPR-070 to EXPR-074 ask for.
- [x] **VIEW-005**: The checker shall treat `View` as not data, and shall reject a function whose result type is or holds `View`.
- [x] **VIEW-006**: The checker shall accept as a line of a view a `state` or `action` as VIEW-100 says, a `const`, an `if`, a `match`, a `for`, or an expression that gives a `View`, and shall take the body, and each block in it that is not a function value's, to give the Views of its lines in order as one `View`.
- [x] **VIEW-007**: If a line of a view gives a value that is not a `View`, then the checker shall reject it as unused.
- [x] **VIEW-008**: If a view holds `var`, `while`, `return`, `break`, `continue`, `try`, `fail`, `with` or `together` outside a function value, then the checker shall reject it and suggest a function.
- [x] **VIEW-009**: Where a view's last parameter is a `View`, the checker shall take the block after a use of that view as that parameter's value, shall reject a use that gives it inside the parentheses, and shall let parameters that have a value to use when none is given stand before it.
- [x] **VIEW-010**: If a block follows a use of a view that has empty parentheses, that is not a statement of its own in a view, or whose last parameter is not a `View`, then the checker shall reject it and show the line as it should be.
- [x] **VIEW-011**: If a view can show itself, directly or through other views, then the checker shall reject it and name the views of the circle.
- [x] **VIEW-012**: If a view uses a state without being given the app, then the checker shall reject it.
- [x] **VIEW-013**: When an `if` in a view has no `else` and its condition does not hold, the view shall show nothing for it.

## Actions from a view

- [x] **VIEW-020**: When an action is written with its values in a view, the program shall make an `Action` and leave the state unchanged.
- [x] **VIEW-021**: The checker shall accept an action's name alone where a function is expected, as a function from the action's values to an `Action`.
- [x] **VIEW-022**: When an element that holds an `Action` is pressed, the screen shall run that action as VIEW-050 says.
- [x] **VIEW-023**: When the text of a `Field` changes, the screen shall run the action its `change` gives for the new text, if it has one.
- [x] **VIEW-024**: When a `Field` whose text has changed is left, or Enter is pressed in it, the screen shall run the action its `done` gives for the text, and when Enter is pressed the action of its `enter`, for each it has.

## The same element next time

- [x] **VIEW-030**: If a `for` in a view does not end its first line with `keyed` and a value that is `Equal`, then the checker shall reject it and show the line with `keyed`.
- [x] **VIEW-031**: If `keyed` stands anywhere but at the end of the first line of a `for` in a view, or after the closing parenthesis of a line of a view that uses a view, then the checker shall reject it.
- [x] **VIEW-035**: The checker shall accept `keyed` and an `Equal` value after a line of a view that uses a view, before its block of children, and the screen shall treat that view under a different key as another one.
- [x] **VIEW-032**: If two turns of one `for` in a view give equal keys, then the program shall treat it as a bug whose message shows the key.
- [x] **VIEW-033**: The screen shall treat a view or an element as the same one as before when it comes from the same line of the same view, reached through the same lines and the same keys, and shall then leave an element what it owns and a view its memory.
- [x] **VIEW-034**: When a view or an element is not the same one as any before, the screen shall give it none of what belonged to another, and shall start a view's states from their starting values.

## Elements

- [x] **VIEW-040**: The standard library shall declare `Words`, `Readout`, `Button`, `Toggle`, `Field`, `Row`, `Column` and `Page` as views, each with the inputs the sample programs give them.
- [x] **VIEW-041**: `Readout`, `Button`, `Toggle` and `Field` shall each have a `label` that must be given, and `Page` a `title`.
- [x] **VIEW-042**: While an element has reported a value it owns that the program has not yet handled, or the view gives the value it gave before, the element shall keep its own value.
- [x] **VIEW-043**: When the program has handled everything an element reported, and the view's value differs both from what the view gave before and from what the element last reported, the element shall take the view's value.
- [x] **VIEW-045**: The standard library shall mark which values an element owns, among them a field's text and cursor, a scroll's place and a player's position, and `lidra intent` shall list them.
- [x] **VIEW-044**: When the person asks to go back and the `Page` shown has a `back`, the screen shall run that action.

## Running

- [x] **VIEW-050**: When an action arrives, `screen.run` shall run it and each action that one gives back, work out the views and the jobs for what they leave, call `save` if one was given and an action of the app ran, and only then replace the app's state and the views' memory, show the views and start and stop jobs.
- [x] **VIEW-051**: If an action of the step or `save` gives back an error, then the app's state and every view's memory shall stay as they were and the screen shall show the error's words in a notice, as its first element, until the next step has been handled.
- [x] **VIEW-052**: If an action, a view or `jobs` meets a bug, then the app's state and every view's memory shall stay as they were, and the screen shall report the bug on standard error and say in the notice that the press did nothing.
- [x] **VIEW-057**: When a step runs no action of the app, `screen.run` shall not call `save`.
- [x] **VIEW-058**: Where `screen.run` is given `record`, it shall call it after each step that worked with a `Did` for each action the step ran, in order, holding the action's name, its values as `Json` and the place of its view, empty for an action of the app, such that the app's actions in order give the app's state and all of them give the screen.
- [x] **VIEW-053**: If working out the views or the jobs for the starting state meets a bug, then the program shall end with that message.
- [x] **VIEW-054**: The checker shall accept `system.Screen` as an access that `main` may ask for, and `screen.run` with `start` and `save` as STR-044 to STR-046 say.
- [x] **VIEW-055**: If the view given to `screen.run` does not take the app as its only input, then the checker shall reject the call.
- [x] **VIEW-056**: When the window is closed, `screen.run` shall stop every job and end.

## Slow work

- [x] **VIEW-060**: If `jobs` is not a function from the app to a list of `Equal` data, or `work` is not a function from one item of that list to an `Action` that lists no errors, or one is given without the other, then the checker shall reject the call.
- [x] **VIEW-061**: When `screen.run` starts, and after each action that worked, it shall start `work` as a task for each job equal to none on the list before, and stop as TOG-020 says the task of each job no longer on the list.
- [x] **VIEW-062**: When `work` gives back an action for a job still on the list, the action shall run as one that arrived. If the job is no longer on the list, then the action shall be dropped.
- [x] **VIEW-063**: While a job stays on the list after its `work` has ended, `screen.run` shall not start it again.
- [x] **VIEW-064**: Equal jobs on one list shall count as one job.
- [x] **VIEW-065**: If `work` meets a bug, then the program shall report it on standard error and treat the job as ended.
- [x] **VIEW-067**: Where `work` has a parameter `tell: fn(Action)`, `screen.run` shall give it a function that runs the action it is given as one that arrived and gives control back when that step has ended.
- [x] **VIEW-068**: If `tell` is called for a job no longer on the list, then the action shall be dropped.
- [x] **VIEW-066**: `terminal.run` shall take `jobs` and `work` with the meaning of VIEW-060 to VIEW-068.

## Tests

- [x] **VIEW-070**: `read()` on a `View` or a mock screen shall give one text for each element in order: the title of a `Page`, the words of `Words` and of a notice, the label of a `Button`, `label: value` for a `Readout` or `Field`, `label:` where that value is empty, and `label: on` or `label: off` for a `Toggle`.
- [x] **VIEW-071**: The checker shall count `test doing steps shows lines` as passed when, after `main` has run with mock access of every kind it asks for and the steps have been done in order, each of the lines is among those the screen reads.
- [x] **VIEW-072**: `Press(label)` shall press the one element with that label that can be pressed, `Type(into:, text:)` shall give the one `Field` with that label that text and send its change, `Enter(label)` shall press Enter in that field, and `Back` shall ask to go back.
- [x] **VIEW-073**: If a step names a label that no such element or more than one has, then the test shall fail and list the labels on the screen.
- [x] **VIEW-074**: In a test, at the start and after each step, each job shall run until it ends or can go no further, in the order of the list and as TOG-040 says, and their actions shall run before the next step. Mock time shall move by at most a minute between two steps.
- [x] **VIEW-075**: `screen.run` on a screen made by `system.Screen.mock(steps:)` shall do the steps and end when they are used up and no job can go further.
- [x] **VIEW-076**: If a `doing` test stands in a file with no `main`, or one whose `main` asks for no `system.Screen`, then the checker shall reject it.

## Skipping

- [x] **VIEW-088**: When a view's inputs and memory are the same as when it was last worked out for the same place, the screen shall keep its elements without running its body, counting two function values as the same when they have the same code and hold the same values.
- [x] **VIEW-089**: What the screen shows shall be the same as if every view had been worked out again.

## What a view remembers

- [x] **VIEW-100**: The checker shall accept `state name: Type = value` lines and then `action` lines as the first lines of a view's body, before any `const` or line that shows.
- [x] **VIEW-101**: If a `state` or `action` stands in a view after another kind of line, or inside a block of the view, then the checker shall reject it and show where it belongs.
- [x] **VIEW-102**: If the type of a view's state is not data, or its starting value is not known while building, then the checker shall reject it, and where the value uses an input shall suggest an `Option` that starts as `None`.
- [x] **VIEW-103**: If the name of a view's state or action repeats a name already usable in the view, or another state or action of that view, then the checker shall reject it.
- [x] **VIEW-104**: The checker shall let a view's action give its view's states new values as an app's action does, and read the view's inputs, with the forms a function body may hold.
- [x] **VIEW-105**: If a view's action lists `fails`, uses `try` or `fail`, gives a state of the app or of another view a new value, or is given access, then the checker shall reject it.
- [x] **VIEW-106**: The checker shall accept `-> Action` or `-> Option<Action>` on a view's action, and no other result type.
- [x] **VIEW-107**: If a view's action gives back an action of its own view, then the checker shall reject it.
- [x] **VIEW-108**: When a view's action that gives back an action runs, the screen shall run the action given, in the same step and after it.
- [x] **VIEW-109**: When a view's action is written with its values among that view's lines, or its name stands alone where a function is expected, the program shall make an `Action` bound to that view's place and change nothing.
- [x] **VIEW-110**: If a view's state or action is named outside its view, then the checker shall reject it as unknown.
- [x] **VIEW-111**: Among a view's lines and in function values there, the checker shall treat a view's state as a fixed value, and shall reject giving it a new value outside the view's actions.
- [x] **VIEW-112**: When a view is no longer shown, the screen shall drop its memory.
- [ ] **VIEW-113**: While a row of a long list stays in the list, the screen shall keep its memory, whether or not the row is in sight.
- [x] **VIEW-114**: `save`, `jobs`, `after` tests and `state.after` shall be given the app's state only.
- [x] **VIEW-115**: `lidra intent` shall list, after the app's states and actions, each view that has states or actions, with those states, those actions, the rules they keep, and the actions of the app each can give back.
- [x] **VIEW-116**: `read()` on a `View` that no screen holds shall show each view with its starting memory.
- [x] **VIEW-117**: Steps of a `doing` test and of a mock screen shall run views' actions as presses and typing do on a real screen.
- [x] **VIEW-118**: If an `Action` bound to a view arrives when that view is no longer shown, then the screen shall drop it.
