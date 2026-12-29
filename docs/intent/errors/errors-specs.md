# Errors specs

Design: [errors-design.md](errors-design.md). Those the calculator needs are in phase 2,
those about other languages in phase 6, and the rest in phase 3. The
[flow specs](../flow/flow-specs.md) hold how an error is written in a `match`.

## Declaring and handling

- [x] **ERR-001**: When `fail` runs, the function shall end and give back that error.
- [x] **ERR-002**: If a function can give back an error that is not in its `fails` list, then the checker shall reject it and name the error.
- [x] **ERR-003**: If a function lists an error that it can never give back, then the checker shall reject the list.
- [x] **ERR-004**: If a call that can fail is neither under `try` nor in a `match`, outside a test, then the checker shall reject it and name the errors.
- [x] **ERR-005**: When a call under `try` gives back an error, the calling function shall end and give back the same error.
- [x] **ERR-006**: If a `match` on a call that can fail has no branch for a listed error, then the checker shall reject it.
- [x] **ERR-007**: When `main` gives back an error it lists, the program shall write the error's words to standard error and end with exit code 1.
- [x] **ERR-008**: When a test calls a function that gives back an error the test does not expect, the test shall fail and show the error's words.
- [x] **ERR-009**: The checker shall accept `fail` wherever a value of any type is expected.
- [x] **ERR-010**: When an `action` gives back an error, the app's state shall be what it was before the action.
- [x] **ERR-011**: Every error shall have a `message` holding its words with its values filled in, and each of its values as a field.
- [x] **ERR-012**: When `fail name` is given a name that `as` made in a `match`, the function shall give back that error unchanged, and the checker shall count it as able to give back each error that pattern lists.
- [x] **ERR-013**: Where `as` follows a pattern that lists more than one error, the checker shall give the name the type `Error`, which has `message` and no other field.
- [x] **ERR-014**: The checker shall accept `Error` as the type of a parameter, field or item, and any error as a value of it. If `Error` stands after `fails`, or `fail` is given an `Error` that no `as` made, then the checker shall reject it.

## Operations and bugs

- [x] **ERR-020**: If an `Int` or `Decimal` is divided by a value the checker cannot see is not zero, then the operation shall be treated as able to fail with `DivideByZero`.
- [x] **ERR-021**: If a number made into a smaller whole-number type does not fit, then the making shall fail with `TooBig`.
- [x] **ERR-022**: If a bug happens inside an `action`, then the app shall abandon the action, keep the state it had before, report the line and goal, and carry on.
- [x] **ERR-023**: If a bug happens outside an `action`, then the program shall report the line and goal and end with a non-zero exit code.
- [x] **ERR-024**: When `plus`, `minus` or `times` gives a result too big to hold, it shall fail with `TooBig`.

## Other languages

- [x] **ERR-040**: The checker shall treat every call to a library in another language as able to fail with that language's kind of `ExternalError`.
- [D] **ERR-041**: When a JavaScript or Java call throws, or a Rust or Go call gives back an error or panics while the call is running, the call shall fail with that language's kind of `ExternalError`, holding the library, name, code, message and trace where the original had them.
- [x] **ERR-042**: When an outside error's name, code or type matches one its import names with `as`, the call shall fail with the Lidra error given there instead.
- [D] **ERR-043**: When a Lidra function called from another language gives back an error, the wrapper shall report it as an exception in JavaScript and Java, a `Result` in Rust, and an `error` in Go.
- [D] **ERR-044**: When a function lists `ExternalError`, the checker shall accept it as covering every language's kind.
- [x] **ERR-045**: When JavaScript throws a value that is not an error object, the call shall fail with `JSError` holding that value's text as its message.
- [x] **ERR-047**: When a C function gives a result that its shape says means an error, the call shall fail with `CError`.
- [x] **ERR-048**: The checker shall accept one `try` as covering every call in the expression that follows it, apart from calls inside braces.
