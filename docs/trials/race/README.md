# Trial: races that a test in one order misses

One Linux machine, Lidra at `c3a7b2d`, GCC 13.3, Go 1.27, Rust 1.100, Valgrind from Ubuntu 24.04.

## In Lidra

`tickets.lid` sells one seat to two buyers. Each looks whether a seat is free and then takes it, in two steps.

- `lidra test` passes, because its tasks run in one fixed order.
- `lidra run` tries it 20,000 times on real threads. The seat was sold twice 26, 27 and 32 times in three runs.
- `orders.patch` makes tests try the order that `LIDRA_ORDER=<number>` picks. A task then lets others go first before
  each use of a `Locked`, a queue or access. 16 of the first 40 orders sold the seat twice.
- `examples/links.lid` and `examples/word_count.lid` passed in each of 30 orders.

## In libraries of other languages

Two threads call one function that adds to a plain number (`libs/`).

| Library | Detector | Found |
|---|---|---|
| C, built with ThreadSanitizer, the caller built without | GCC's ThreadSanitizer | Yes |
| C, ready built, only the caller built with it | GCC's ThreadSanitizer | No |
| C and Rust, ready built, the C one without any names | Valgrind's Helgrind | Yes |
| C that is right, handing data over with an atomic flag | ThreadSanitizer | No report, which is right |
| The same, ready built | Helgrind, and DRD | A race that is not there |
| Go, between its own goroutines, `-race` and `c-archive` | Go's | Yes, once linked with `-no-pie`. Otherwise it could not start |
| Go, between two calls from C threads | Go's | No |

A loop over memory took 0.15 s plain, 2.2 s with ThreadSanitizer and 3.5 s under Helgrind. Rust takes
`-Zsanitizer=thread` in its nightly compiler only. Clang's ThreadSanitizer needs a package that Ubuntu's `clang` leaves out.
