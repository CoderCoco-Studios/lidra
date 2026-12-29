# Tabs, choices, days and kinds of field: specs

Design: [pickers-design.md](pickers-design.md). `[x]` implemented, `[ ]` to do, `[D]` deferred.

- [x] **PICK-001**: The standard library shall declare `Tabs(tabs:)` with a block, `Tab(label:, selected:, press:)`, `Pictured(label:, selected:, press:, picture:)`, `Choice(label:, options:, chosen:, change:)`, `DayField(label:, day:, change:)` with a `Date` or `None`, and `kind:` on `Field` with `Plain`, `Email`, `Number`, `Phone`, `WebAddress` and `Secret`.
- [x] **PICK-002**: Every layer that draws shall have them.
- [x] **PICK-003**: `read()` shall give the selected tab as `label: chosen` and any other by its label, a `Choice` and a `DayField` as `label: value`, and a `Secret` field as `label: hidden`, or `label:` when it is empty.
- [x] **PICK-004**: If `chosen` is none of the `options`, or not exactly one `Tab` is selected, then the test or run shall treat it as a bug that names the label.
- [x] **PICK-005**: `Type` shall give a `DayField` a day written as `2026-12-26`, and `Pick(label:, option:)` shall choose from a `Choice`.
- [x] **PICK-006**: If what is typed into a `DayField` in a terminal is not a day, then the program shall keep its day and show a notice that says how one is written.
- [x] **PICK-007**: When the program has handled the option or the day that a person picked, and the view still gives the one from before, the element shall show the view's again.
