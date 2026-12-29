# Libraries that a package brings along: specs

Design: [carried-design.md](carried-design.md). `[x]` implemented, `[ ]` to do, `[D]` deferred.

- [x] **CARRIED-001**: The package shall hold each C, Rust or Go library that the library imports and that can run inside a program, and the helper of every other. If an import needs the system's own copy, then `lidra export` shall refuse and say which and why.
- [x] **CARRIED-002**: If the runtime of a helper is missing, then the call that needs it shall fail with the import's error, which says what to install.
- [x] **CARRIED-003**: A Lidra library that can reach a helper shall be packed, and its functions that can reach one called, as CALLED-004 and CALLED-051 say for access.
- [x] **CARRIED-004**: The package shall hold the files of its helpers, and the first call that needs one shall unpack them once into a folder of the user's that no other user can write to.
- [x] **CARRIED-005**: If a library inside the package crashes, then the call shall fail with the import's error, the caller's program shall go on, and the next call shall start the library anew.
- [x] **CARRIED-006**: When a call ends, whether or not it was cut short, the package shall let go of what it lent to a library and of what it holds in one.
- [x] **CARRIED-007**: When the caller's program is copied by `fork`, the copy shall start helpers of its own and shall share no list with the first.
- [x] **CARRIED-008**: While a Python library keeps an array over a list of a call that is over, the array shall stay as it was, and the list's memory shall go back to the system once Python lets go of it.
