# Data specs

Design: [data-design.md](data-design.md). "Reject" means report a problem and not
run the program. All are in phase 3.

## Records and cases

- [x] **DATA-001**: The checker shall accept `type Name { field: Type ... }` as a record, with its fields on lines of their own or separated by commas, and `value.field` as reading one.
- [x] **DATA-002**: If the making of a record leaves out a field, or code reads a field the record does not have, then the checker shall reject it.
- [x] **DATA-003**: The checker shall accept `type Name = A | B(field: Type)` as a type that is one of its cases, each case with or without fields, and a case written by its name alone.
- [x] **DATA-004**: Where a case's name is shared by types the file can see and is written without `Type.` before it, the checker shall take the case of the type that the place asks for, or else the program's own name over the standard library's. If neither tells which is meant, then the checker shall reject it and show both forms.
- [x] **DATA-005**: If a type contains itself other than through a case, an `Option` or a collection, or has no case that does not contain it, then the checker shall reject it.
- [x] **DATA-006**: The checker shall accept a record or case type with names in `< >` that stand for types, as in `Page<T>`.
- [x] **DATA-007**: When a record that has rules is made, the program shall run each rule in order, and the making shall fail with `Type.rule` for the first that does not hold, an error whose words are the rule's.
- [x] **DATA-008**: Where every value given to the making of a record with rules is written in the code or is a `const` worked out while building, the checker shall run the rules, reject the making if one does not hold, and otherwise treat it as unable to fail.
- [x] **DATA-009**: `record.copy(field: value)` shall give a record equal to the first except for the fields named, running the record's rules as its making does.
- [x] **DATA-010**: If `=` gives a new value to a part of a record that has rules, then the checker shall reject it and suggest `copy`.

## Changing data

- [x] **DATA-020**: When `=` gives a part of a `var` or state a new value, by a path of fields, list positions and map keys, the name shall then hold a value equal to the old one except for that part.
- [x] **DATA-021**: When the last step of such a path is a map key the map does not have, the program shall add it after the keys already there.
- [x] **DATA-022**: If such a path goes through a list position that does not exist, or through a map key the map does not have before its last step, then the program shall treat it as a bug.
- [x] **DATA-023**: `list[n]` shall give `Some(item)` for a position from 0 up to one less than the count and `None` for any other, and `map[key]` shall give `Some(value)` for a key it has and `None` otherwise.
- [x] **DATA-024**: A `Map` and a `Set` shall keep their keys and items in the order they were first added.
- [x] **DATA-025**: If the key type of a `Map` or the item type of a `Set` does not keep `Equal`, then the checker shall reject it.

## Working for many types

- [x] **DATA-030**: The checker shall work out what each type name in `< >` of a function stands for from the values a call gives or from the type wanted of its result.
- [x] **DATA-031**: If what such a name stands for cannot be worked out, then the checker shall reject the call and ask for a type on the name that receives the result.
- [x] **DATA-032**: If a call is written with types in `< >`, then the checker shall reject it.
- [x] **DATA-033**: If a function uses `==` on a value whose type is a name in `< >` without `Equal` or `Ordered`, uses `<` on one without `Ordered`, or uses one where data is needed without any promise, then the checker shall reject it and name the promise to add.
- [x] **DATA-034**: If a call gives a type that does not keep the promise asked of it, then the checker shall reject it and say why, naming the field that is the reason where there is one.
- [x] **DATA-035**: The checker shall count a type as keeping `Data` when it is a basic type or a record, case or collection of types that keep `Data`; `Equal` when it keeps `Data` and holds no `Float`; and `Ordered` when it is a whole-number type, `Decimal`, `Text`, or a named type made from one of them.

## Functions that can fail, given to others

- [x] **DATA-040**: If a function is given where a function type is expected and can give back an error that type does not list, then the checker shall reject it.
- [x] **DATA-041**: Where a name in `< >` stands after `fails` in a parameter's function type, the checker shall take it to stand for the errors of the function given, and count those errors wherever the name stands in the called function's own `fails` list.
- [x] **DATA-042**: If a name in `< >` is used both as a type and after `fails`, then the checker shall reject it.
- [x] **DATA-043**: In a `match` inside such a function, the name shall be a pattern that covers every error it stands for, and `as` after it shall give a value of type `Error`.
- [x] **DATA-044**: The checker shall count a `try` inside a function value toward that value's own errors and not toward those of the function around it.

## What is data

- [x] **DATA-050**: The checker shall count as not data: a function, a `View`, an access, a queue, a value that must be closed, a handle to another language's value, and any record or case with a field that is not data.
- [x] **DATA-051**: If an app's state, an action's or error's value, an item of a `Queue`, or a `const` outside a function is not data, then the checker shall reject it and name the field that is the reason.
- [x] **DATA-052**: Where a record's field holds a function, `record.field(values)` shall call it.
