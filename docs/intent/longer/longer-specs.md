# Longer motion specs

Design: [longer-design.md](longer-design.md).

- [x] **LONG-001**: The standard library shall declare the traits `Tied(to:, from:, end:, look:)` and `Stages(stages:, again:)`, the record `Stage(look:, how:)`, the type `Again` with `Once`, `Times(count:)` and `Forever`, and an optional `label` of `Scroll`.
- [x] **LONG-002**: A layer shall carry an element with `Tied` to its `look` as the named `Scroll`, `Drag` or `Page` goes from `from` to `end` points, and back, with no answer from the program.
- [x] **LONG-003**: If a test shows an element tied to a label that no `Scroll`, `Drag` or `Page` shown has, then the test shall fail and name the label.
- [x] **LONG-004**: A layer shall carry an element through its `Stages` in order, each as its `how` says, as often as `again` says, and leave it in the last look.
- [x] **LONG-005**: When a look changes and its `Stages` do not, a layer shall carry them on, and when they do change it shall begin the new ones.
- [x] **LONG-006**: While the system asks for less motion, a layer shall change a `Tied` look at the half way point at once, show `Stages` at their end, and leave an element with `Forever` in its own look.
- [x] **LONG-007**: If a look written inside `Tied` or a `Stage` holds a variant, `Hidden` or a trait of motion, then the checker shall reject it and name the trait.
- [x] **LONG-008**: `Tied` and `Stages` shall count as finish under LAYER-020.
- [x] **LONG-009**: While an element's look is `Tied` to a `Scroll` or a `Page`, a layer shall leave that `Scroll` or `Page` where the person put it when the look changes the room that elements take.
