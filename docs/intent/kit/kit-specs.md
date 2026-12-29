# Agent kit specs

Design: [kit-design.md](kit-design.md).

## The guide

- [x] **KIT-001**: When `lidra guide` is used, the tool shall print the guide and exit with 0, without needing Clang or a file.
- [x] **KIT-002**: The guide shall be at most 7,000 bytes, which is under 2,000 tokens.
- [x] **KIT-003**: Every block of code in the guide and in its other pages shall be a whole program, and shall pass `lidra test`.
- [x] **KIT-004**: When `lidra guide screens` is used, the tool shall print the page about screens.
- [x] **KIT-005**: When `lidra guide libraries` is used, the tool shall print the page about libraries from other languages.
- [x] **KIT-006**: When `lidra guide tests` is used, the tool shall print the page about long tests, mocks and what no test runs.
- [x] **KIT-007**: When `lidra guide packages` is used, the tool shall print the page about using and making packages written in Lidra.

## Looking things up

- [x] **KIT-010**: When `lidra guide` is given a type that programs can use, the tool shall print its declaration, how one is made or mocked, and each function on it once, with its inputs, defaults, result and errors, and nothing about how it works inside.
- [x] **KIT-011**: When `lidra guide` is given another name that the library exports, the tool shall print its declaration.
- [x] **KIT-012**: When `lidra guide` is given the name of an example, the tool shall print the whole program.
- [x] **KIT-013**: If `lidra guide` is given a word that Lidra does not have, then the tool shall name the closest one if it differs by one or two characters, list what can be asked for, and exit with 2.
- [x] **KIT-014**: If `lidra guide` is given a name that only the library itself can use, then the tool shall treat it as a word that Lidra does not have.
- [x] **KIT-015**: When `lidra guide` is given the name of a function on a type, alone or after its type and a dot, the tool shall print each function of that name with its type.
- [x] **KIT-016**: When `lidra guide` is given a word of the language, the tool shall print the form it takes. Where a name has something that its declaration does not say, such as how one is made, the tool shall print that after it.
