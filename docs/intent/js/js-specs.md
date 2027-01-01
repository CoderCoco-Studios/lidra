---
prefix: JS
---
# JavaScript libraries Specs

## Types

- [x] **JS-001**: The tool shall read a package's types from its TypeScript declarations, or from its `@types` package where it has none.
- [x] **JS-002**: The tool shall turn each TypeScript type into the shape that the design's table gives.
- [x] **JS-003**: Where an input can be one of several kinds, the tool shall write the kind that the program's calls give.
- [x] **JS-004**: Where an input can be one of several texts, the checker shall reject any other text written in the call.
- [x] **JS-005**: A program shall run without TypeScript on the machine.
- [x] **JS-006**: The tool shall find a package where the program's lock says it is, and Node shall find the same one.

## Running

- [x] **JS-010**: All JavaScript imports of a program shall share one Node.
- [x] **JS-011**: When a call gives back a promise, the call shall wait for it, and other calls shall carry on meanwhile.
- [x] **JS-012**: A function given to a library shall say how many inputs it has.
- [x] **JS-013**: While no call waits for a Lidra function, the helper shall let Node's own timers and connections carry on.
- [x] **JS-014**: The program shall send what a library prints to standard error.
- [x] **JS-015**: Where Node is too old for its permission mode, the program shall run without it and say in its warning that access is not held back.

## Access

- [x] **JS-020**: Node shall run with its permission mode on, allowing the reading of the program's packages and what the imports' `access` lines list.
- [x] **JS-021**: When a library is refused something, the call shall fail with an error that names the `access` line to add.
- [x] **JS-022**: If `access everything` has no reason, then the checker shall reject it.
- [x] **JS-023**: Where the Node on the machine cannot refuse the network, `lidra check` shall say so for an import that does not list `system.Network`.
- [x] **JS-024**: `lidra intent` shall list what the JavaScript imports of a program may reach together.
- [x] **JS-025**: Where a library may give or take nothing instead of a value that stays in it, the typings shall say `Option` of that value's type.
