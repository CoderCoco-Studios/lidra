# Pointers specs

Design: [pointers-design.md](pointers-design.md). "Reject" means report a problem and not
run the program. All are in phase 6.

## Lending a place

- [x] **PTR-001**: The checker shall accept `shared name: Type` as an input of a function, inside which the name can be given a new value as a `var` can.
- [x] **PTR-002**: When a function that was lent a place returns without an error, the place shall hold what the input's name held last.
- [x] **PTR-003**: The checker shall accept for such an input `shared` before a `var`, a state inside an action, another `shared` input, or a field, list position or map key of one, and `shared name` alone where the input has the same name.
- [x] **PTR-004**: If a call gives such an input a value without `shared`, or writes `shared` for an input that is not, then the checker shall reject it and show the right form.
- [x] **PTR-005**: If a call lends a place twice, a place and a part of it, or a place that another input of the call reads, then the checker shall reject it and name both.
- [x] **PTR-006**: If two places lent by one call differ only by a list position or map key that is not fixed, then the checker shall reject it as it does the same place.
- [x] **PTR-007**: If a `shared` input is used by a function value, or a task in `together` lends a place from outside itself, then the checker shall reject it.
- [x] **PTR-008**: When a function that was lent a place gives back an error, the place shall hold what it held before the call.
- [x] **PTR-009**: If a lent place is a list position that does not exist or a map key the map does not have, then the program shall treat it as a bug.
- [x] **PTR-010**: If a lent place is part of a record that has rules, then the checker shall reject it and suggest `copy`.
- [x] **PTR-011**: Where nothing else holds a lent list or map and the function cannot fail after its first change, changing it shall not copy it.
- [x] **PTR-012**: The checker shall accept `shared` in the type of a function value, and tell it apart from the same type without it.
- [x] **PTR-013**: Where `shared` is not right before a name, the checker shall treat it as a name of the program's own.
- [x] **PTR-014**: The type for data that several tasks change shall be `Locked`, and the checker shall answer `Shared` with that name.

## Pools

- [x] **PTR-020**: `Pool.place(item:, into:)` shall put an item in the pool it is lent and give a `Ref` to it.
- [x] **PTR-021**: `pool[ref]` shall give `Some(item)` while the item is there and `None` after it was removed, also when its place is used again.
- [x] **PTR-022**: When `=` gives `pool[ref]` a new value or `pool[ref]` is lent, that item alone shall change, and it shall be a bug where the item was removed.
- [x] **PTR-023**: `pool.remove(ref)` shall give a pool without that item, and the same pool where it is not there.
- [x] **PTR-024**: `pool.count` shall give how many items there are, and `for ref, item in pool` go through them in the order they were placed.
- [x] **PTR-025**: A `Ref` shall keep `Equal`, be data whatever it points at, and hold nothing in memory.
- [x] **PTR-026**: A `Pool` of data shall be data, and read back from its JSON with every `Ref` finding what it found before.
- [x] **PTR-027**: When a pool whose items point at each other in a circle is no longer used, its memory shall be freed.
- [x] **PTR-028**: If a `Ref` to one type is used on a pool of another, then the checker shall reject it.
