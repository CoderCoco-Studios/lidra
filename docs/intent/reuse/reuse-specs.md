# Reusing data types specs

Design: [reuse-design.md](reuse-design.md). "Reject" means report a problem and not
run the program. All are in phase 6.

## Parts

- [x] **REUSE-001**: The checker shall accept `include Name` on a line of its own in a record, which then has the fields of the record `Name` in that place, in their order.
- [x] **REUSE-002**: The checker shall accept as a part an imported record, and one that includes parts itself.
- [x] **REUSE-003**: If two parts, or a part and the record, have a field of the same name, then the checker shall reject it and name both.
- [x] **REUSE-004**: If a record includes itself, through others or not, or includes what is not a record, then the checker shall reject it.
- [x] **REUSE-005**: When a record is made or copied, the rules of its parts shall run before its own, and the first that does not hold shall fail with `Record.rule` and that rule's words.
- [x] **REUSE-006**: If two rules a record has through its parts, or its own, share a name, then the checker shall reject it and name both.
- [x] **REUSE-007**: The JSON of a record shall hold the fields of its parts beside its own.
- [x] **REUSE-008**: Where `include` is not followed by a type's name, the checker shall treat it as a field of that name.

## Functions on a part

- [x] **REUSE-010**: The checker shall accept `<T: Part>` and `<T: Part + Other>` on a function, and let it read and copy the fields of those parts on a `T`.
- [x] **REUSE-011**: If a call gives such a function a type that is not each of the parts and does not include them, then the checker shall reject it and name the part that is missing.
- [x] **REUSE-012**: When `copy` is used on a `T`, the result shall be the same type, with every other field as it was.
- [x] **REUSE-013**: After `fails`, a `T` limited to a part shall stand for the rules that the type given can break, and for nothing where it has none.
- [x] **REUSE-014**: If a function copies a `T` without `try` and `fails T`, or handling, then the checker shall reject it.
- [x] **REUSE-015**: If a value is given where one of its parts is wanted, then the checker shall reject it and show the function written with `<T: Part>`.

## What an agent sees

- [x] **REUSE-020**: When two records of a program have three or more fields of the same names and types that no part gives them, `lidra check` shall warn, name both records and the fields, and carry on, unless one of the two has `keeps` with a choice.
- [x] **REUSE-021**: When `lidra guide` is given a record of the program or library that others include, the tool shall print its fields, its rules and each function whose `T` is limited to it.
