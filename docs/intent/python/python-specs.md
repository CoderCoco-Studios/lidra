# Python libraries: specs

Design: [python-design.md](python-design.md). `[x]` implemented, `[ ]` to do, `[D]` deferred.

## Types

- [x] **PY-001**: When a program imports from a Python package, the tool shall read its types from the package's own hints, then from typeshed's package, and then from its code as a `guess`.
- [x] **PY-002**: The tool shall map Python's types as the table in the design says, and shall write the shape with Python's own input names.
- [x] **PY-003**: The tool shall find the module that offers an imported name and write it in the typings, and if several do, the check shall list them.
- [x] **PY-004**: The shape shall leave out inputs with a default that the program does not give.
- [x] **PY-005**: If an `int` from Python does not fit in `Int`, then the call shall fail and say so.
- [x] **PY-006**: The program shall hold a numpy array, take numpy's single numbers as ordinary ones, and copy an array out where the shape says `List`.
- [x] **PY-007**: When the last holder of a value that Python uses in `with` lets go, the helper shall close it.

## Errors

- [x] **PY-008**: When Python raises an exception, the call shall fail with a `PythonError` that has its words, its class and the line where it was raised.
- [x] **PY-009**: An import's `error` line shall take the class it names and every class that comes from it.

## Running

- [x] **PY-010**: One Python shall serve all Python imports of a program, started in the background as `main` begins where a call to one can be reached.
- [x] **PY-011**: Python shall load packages only from what `packages.lock` lists.
- [x] **PY-012**: Calls shall run one at a time, unless the import says `together` or the function is `async`.
- [x] **PY-013**: If a library opens a file, starts a program or connects without the `access` line for it, then the helper shall refuse it, and the error shall name the line to add.
- [x] **PY-014**: The tool shall fetch wheels only, unless the package's line has `scripts` and a reason.
- [x] **PY-015**: When the helper ends during a call, the call shall fail with a `PythonError`, and the next call shall get a new helper.

## Big lists

- [x] **PY-016**: On Linux, when a program gives a Python library a list of numbers of 64 KB or more, and the library takes arrays, the library shall get an array over the program's own memory.
- [x] **PY-017**: When a Python library writes into such an array, the program's list shall not change.
- [x] **PY-018**: While Python keeps such an array, a change that the program makes to the list shall not show in the array.
- [x] **PY-019**: On Linux, where a big list or `Bytes` goes to a library that takes no arrays, or comes back from Python, it shall cross through shared memory and not as text. On other systems it shall cross as a message.
- [x] **PY-020**: On Linux, a program that imports nothing from Python shall keep its lists in ordinary memory.
