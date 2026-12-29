# Memory specs

Design: [memory-design.md](memory-design.md). All are in phase 3.

## Freeing

- [x] **MEM-001**: When the last name or value that holds a text, list, map, record or function value lets it go, the program shall free its memory before the next statement runs.
- [x] **MEM-002**: The memory a program uses shall not grow with the number of turns of a loop whose turns each let go of what they made.
- [x] **MEM-003**: When a value nested a million deep is freed, the program shall free it without a bug and without using call space in proportion to its depth.
- [x] **MEM-004**: When a program ends normally, every value it made shall have been freed.

## Changing in place

- [x] **MEM-010**: When a `var` or state that alone holds a list, map, set, text or record is given a changed form of it, the program shall change the value where it is and copy nothing.
- [x] **MEM-011**: When another name also holds the value, the program shall copy it once for the change, and the other name shall still hold the value as it was.
- [x] **MEM-012**: When a value is given to a function or to another name, the program shall copy nothing.
- [x] **MEM-013**: When an action starts, the program shall copy none of the state, and when it changes one part, only what holds that part.
- [x] **MEM-014**: The program shall keep a `Bool`, a number, and a list's items of a number type directly, without a count.

## Between tasks

- [x] **MEM-020**: When several tasks hold and let go of one value at once, the program shall free it exactly once, after the last of them lets it go.
- [x] **MEM-021**: When a value held by one task alone is changed, the program shall change it in place even if other tasks held it before.

## Going too deep, or running out

- [x] **MEM-030**: If calls nest deeper than Lidra's limit, then the program shall treat it as a bug (ERR-022, ERR-023) whose message suggests a loop.
- [x] **MEM-031**: The limit shall be the same number of calls in a native program on every system and in a WebAssembly program.
- [x] **MEM-032**: The program shall count the depth of each task's calls apart from every other task's.
- [x] **MEM-033**: If a program needs more memory than it can get while an action runs, then the program shall treat it as a bug as ERR-022 says.

## Things outside memory

- [x] **MEM-040**: When the last holder of a handle to another language's value lets it go, the program shall tell that library to release the value.
