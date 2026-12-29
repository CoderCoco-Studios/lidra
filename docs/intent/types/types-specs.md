# Types specs

Design: [types-design.md](types-design.md). "The call
shall fail" means with that language's kind of `ExternalError` (ERR-040). Those the
calculator needs are in phase 2, those about crossing in phase 6, and the rest in
phase 3.

## Numbers

- [x] **TYPE-001**: The checker shall give a whole-number literal the number type its place expects, or `Int` when none is expected.
- [x] **TYPE-002**: The checker shall give a literal with a decimal point the type its place expects if that is `Decimal` or `Float`, or `Decimal` when none is expected.
- [x] **TYPE-003**: If two values of different number types meet in one operation, the checker shall widen a small whole number to `Int`, any whole number to `Decimal`, and `Float32` to `Float`, and shall reject every other mix that has no conversion.
- [x] **TYPE-004**: If the result of `+`, `-` or `*` on `Int` or `Decimal` is too large to hold, then the program shall treat it as a bug (ERR-022, ERR-023).
- [x] **TYPE-006**: The program shall add, subtract and multiply `Decimal` values exactly when the result fits in 34 digits.
- [x] **TYPE-007**: When a `Decimal` result needs more than 34 digits, the program shall round it to the nearest, ties to even.
- [x] **TYPE-008**: When an `Int` is divided by an `Int` with `/`, the result shall be a `Decimal`.
- [x] **TYPE-009**: The program shall calculate `Float` values as IEEE 754 64-bit numbers and `Float32` values as 32-bit ones.
- [x] **TYPE-010**: The result of adding, subtracting or multiplying `Int8`, `Int16`, `Int32`, `UInt8`, `UInt16` or `UInt32` values shall be an `Int`.
- [x] **TYPE-011**: If a number is stored in a smaller whole-number type without being made into that type, then the checker shall reject it.
- [x] **TYPE-012**: When `.clamp()` is used to store a number in a smaller whole-number type, the program shall store the nearest value that type can hold.
- [x] **TYPE-013**: The program shall store each item of a list of a small number type in exactly that type's size, with no gaps.
- [x] **TYPE-014**: If a `UInt64` result is below zero or too large to hold, then the program shall treat it as a bug.

## Text and named types

- [x] **TYPE-020**: The `characters` count of a `Text` shall be the number of Unicode grapheme clusters, and `bytes` the number of UTF-8 bytes.
- [x] **TYPE-021**: If plain `length` is used on a `Text`, then the checker shall reject it and name `characters` and `bytes`.
- [x] **TYPE-022**: If a named type is used where a different named type or its underlying type is expected, then the checker shall reject it.
- [x] **TYPE-023**: When the checker rejects a mix of two named types, the message shall give the words each type was declared with.
- [x] **TYPE-024**: If a plain value, including a literal, is used where a named type is expected, then the checker shall reject it and suggest making one.
- [x] **TYPE-025**: When a value of a named type with rules is made, the program shall run each rule, and the making shall fail with the first rule that does not hold.
- [x] **TYPE-026**: If a named type's value is made from a value known while building and breaks a rule, then the checker shall reject it.

## Crossing into other languages

- [x] **TYPE-040**: If a number leaving Lidra does not fit the receiving type exactly, then the call shall fail.
- [x] **TYPE-041**: If a number entering Lidra does not fit its Lidra type exactly, then the call shall fail.
- [x] **TYPE-042**: If a `Decimal` is given to a floating-point parameter, or a `Float` to a 32-bit one, without a conversion, then the checker shall reject it.
- [x] **TYPE-043**: The program shall carry `NaN`, infinity and negative zero to and from Node unchanged.
- [x] **TYPE-044**: If text entering Lidra is not valid Unicode, then the call shall fail.
- [x] **TYPE-045**: If text holding a zero character is given to a C function that ends text at a zero, then the call shall fail.
- [x] **TYPE-046**: The program shall carry every valid `Text` to and from Java unchanged.
- [x] **TYPE-047**: The program shall turn a null, `undefined` or nil that enters Lidra into `None`.
- [x] **TYPE-048**: The program shall treat a JavaScript `number` as a `Float` unless its shape declares a whole-number type.
