# Values specs

Design: [values-design.md](values-design.md). "Reject" means report a problem and not
run the program. All are in phase 4.

## Names

- [x] **VAL-001**: Every name the standard library exports shall be usable in every file with no import.
- [x] **VAL-002**: If a file declares or imports the name of a basic type, `Option`, `List`, `Map`, `Set`, a kind of access or an error that an access gives back, then the checker shall reject it. Any other name of the standard library shall mean the file's own there.
- [x] **VAL-003**: No function of the standard library shall change the value it is called on.
- [x] **VAL-004**: When code calls a function that a type does not have and other languages use that name for one it has, the message shall suggest the name that Lidra uses.

## Text

- [x] **VAL-010**: `uppercase`, `starts_with`, `ends_with`, `is_letter` and `is_space` shall give what their names say, `is_letter` and `is_space` being false for an empty text.
- [x] **VAL-011**: `replace(each:, with:)` shall give the text with every place that holds `each` changed, searching on after each change, and the text unchanged when `each` is empty.
- [x] **VAL-012**: `after(part)` and `before(part)` shall give the text that follows or comes before the first place that holds the part, and `None` when there is none.
- [x] **VAL-013**: `padded(to:, with:)` and `padded_end(to:, with:)` shall add characters before or after a text until it has at least `to` characters, and never shorten it.

## Numbers

- [x] **VAL-020**: `round`, `floor` and `ceiling` shall work on `Decimal` and `Float`, and `round` shall take a half to the even digit.
- [x] **VAL-021**: `size` shall give a number without its sign, and shall be a bug for the smallest `Int`.
- [x] **VAL-022**: `least(a, b)` and `most(a, b)` shall give one of two values that have an order, and `within(low:, high:)` the nearest number in that range.
- [x] **VAL-023**: `Decimal.to_text(places:, grouped:)` shall put a comma between each three digits before the point when `grouped` is true.
- [x] **VAL-024**: `Int.to_text(base:)` and `Int.read(text, base:)` shall write and read whole numbers in bases 2 to 36, and reading anything else shall fail with `NotANumber`.
- [x] **VAL-025**: `sqrt`, `sin`, `cos`, `tan`, `angle`, `exp` and `log` shall work on `Float` and give the same result on every system.
- [x] **VAL-026**: `Decimal.sqrt` shall give the root to 34 digits, and a root of a number below 0 shall be a bug.
- [x] **VAL-027**: `whole` on a `Decimal` or `Float` shall give an `Int` with what follows the point dropped, failing with `TooBig` when no `Int` holds it, and the message for `Int(n)` on such a number shall suggest it.

## Collections

- [x] **VAL-030**: `take`, `drop`, `reversed`, `joined`, `insert`, `remove` and `replace` on a `List` shall give a list changed as their names say, and the last three shall fail with `NoSuchItem` for a position the list does not have, `insert` accepting the one after the last.
- [x] **VAL-031**: `find` shall give the first item the function accepts, `place_of` the position of the first equal item, and each `None` when there is none.
- [x] **VAL-032**: `any` and `all` shall stop at the first item that settles the answer, and give false and true for an empty list.
- [x] **VAL-033**: `sum` shall give the total of a list of numbers, 0 when it is empty, and `largest` and `smallest` an `Option` of an item.
- [x] **VAL-034**: `grouped_by` shall give a map from each key to its items, keys and items in the order they came.
- [x] **VAL-035**: `without_repeats` shall keep the first of each equal item, `pieces(of:)` give lists of that many items with the last one shorter, and `flat` join the lists of a list. A piece size below 1 shall be a bug.
- [x] **VAL-036**: `paired(with:)` shall give a list of `Pair` records with `left` and `right`, and shall be a bug where the counts differ.
- [x] **VAL-037**: `sorted_by` and `sorted` shall keep the order of items whose keys are equal.
- [x] **VAL-038**: `Map.joined` shall take the other map's value where both have a key, and `both`, `either` and `without` on a `Set` shall give what is in both, in one or the other, and in the first alone.

- [x] **VAL-039**: `sorted_by_each` shall sort by the first key it is given, items with equal first keys by the second, and so on, each `rising` or `falling`, and keep the order of items whose keys are all equal.
- [x] **VAL-044**: Where a call says `stable: false`, `sorted_by` and `sorted_by_each` may give items with equal keys in any order, which shall be the same for the same list on every run and system.
- [x] **VAL-045**: In a function value given to `rising` or `falling` inside `sorted_by_each`, the checker shall work out the input's type from the list.
- [x] **VAL-046**: `sorted_by_each` with no keys shall give the list as it was.

## Bytes

- [x] **VAL-040**: `Bytes` shall have `bytes[at]` giving an `Option` of a number from 0 to 255, and `count`, `take`, `drop` and `joined`.
- [x] **VAL-041**: `Bytes.to_text` shall fail with `NotText` when the bytes are not UTF-8.
- [x] **VAL-042**: `to_base64` and `to_hex` shall write bytes as text, and `Bytes.from_base64` and `Bytes.from_hex` shall read each back and fail with `NotBytes` for any other text.
- [x] **VAL-043**: `sha256` shall give the SHA-256 of the bytes and `sealed_with(key:)` their HMAC-SHA-256.
- [x] **VAL-047**: `Bytes.from_list` shall make bytes from numbers from 0 to 255, and stop the program at any other number.
- [x] **VAL-048**: `Bytes.from_number(number:, size:, order:)` shall write a whole number as 1 to 8 bytes, a negative one in two's complement, with the high end first for `Big` and last for `Little`, and stop the program when it does not fit.
- [x] **VAL-049**: `bytes.number(at:, size:, order:, signed:)` shall read that number back, as one that is never negative unless `signed: true` is given, and give `None` when the bytes are not all there or an `Int` cannot hold it.
