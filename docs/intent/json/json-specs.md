# JSON specs

Design: [json-design.md](json-design.md). "Reject" means report a problem and not
run the program. All are in phase 4.

## Writing

- [x] **JSON-001**: `Json.write(value)` shall give the JSON text of any value made only of data, in the forms of the design's table, with fields in the order they are declared.
- [x] **JSON-002**: If a value written or read holds an access, a function, a queue or a locked value, then the checker shall reject it and name the field.
- [x] **JSON-003**: Reading what `Json.write` wrote shall give a value equal to the first, for every value but a `Float` that is `NaN` or infinite and one over 500 deep, which shall be a bug to write.
- [x] **JSON-004**: `Json.write(value, tidy: true)` shall put each field and item on a line of its own, two spaces deeper than what holds it.
- [x] **JSON-005**: An `Option` directly around another `Option`, or around a `Json`, shall be rejected by the checker when written or read, since `null` would stand for two values. Around a name in `< >` it shall be rejected too.

## Reading

- [x] **JSON-010**: `Json.read(text)` shall give a value of the type the place asks for, and the checker shall reject one whose place asks for none.
- [x] **JSON-011**: If the text is not JSON, or a value does not fit its type, then `Json.read` shall fail with `BadJson(at:, why:)`, `at` naming the place by fields and positions from the top.
- [x] **JSON-012**: Reading shall ignore a field the type does not have, and take a missing field or `null` as `None` where the type allows it, a missing `Json` as `Null`, and either as `BadJson` otherwise.
- [x] **JSON-013**: Reading shall keep every digit of a number, take one with nothing after the point as a whole number, and fail for one that does not fit its type.
- [x] **JSON-014**: If an object has the same field twice, text follows the end, or values are more than 500 deep, then reading shall fail with `BadJson`.
- [x] **JSON-015**: When a value read breaks a rule of its type, reading shall fail with `BadJson` whose `why` is the rule's words.
- [x] **JSON-016**: When an app's state is read and one of its values is missing, the state's starting value shall be used.
- [x] **JSON-020**: Where `names` is `Camel` or `Dashed`, reading and writing shall use `postedOn` or `posted-on` for a field named `posted_on`, and leave the keys of maps and the names of cases as they are.

## Text of any shape

- [x] **JSON-030**: Reading into a `Json` shall give the case for what the text holds, and writing a `Json` shall give that text.
- [x] **JSON-031**: `json.at(name)` and `json.at_place(position)` shall give the part there, and `Null` where there is none.
- [x] **JSON-032**: `Json.read(from: part)` shall read a value of the type the place asks for out of a `Json`, failing as reading a text does.
