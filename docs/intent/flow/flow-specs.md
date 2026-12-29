# Control flow specs

Design: [flow-design.md](flow-design.md). "Reject" means report a problem and not
run the program. All are in phase 3.

## Choosing

- [x] **FLOW-001**: When the condition of an `if` does not hold and an `else if` follows, the program shall test that condition next, and so on down the chain.
- [x] **FLOW-002**: When a `match` runs, the program shall run the first branch whose pattern fits and no other.
- [x] **FLOW-003**: The checker shall read a name in a pattern that starts with a small letter as a new name that fits anything, and `_` as fitting anything and naming nothing.
- [x] **FLOW-004**: If a name in a pattern starts with a capital and is not a case or error the file can see, then the checker shall reject it.
- [x] **FLOW-005**: A number, text or `Bool` written as a pattern shall fit a value equal to it, and `a to b` or `a until b` a number in that range.
- [x] **FLOW-006**: A text pattern with `{name}` parts shall fit a text that holds its fixed parts in order, starting with the first if the pattern starts with it and ending with the last if the pattern ends with it. Each name shall take as little text as it can, and the last name what is left.
- [x] **FLOW-007**: If two `{name}` parts of a text pattern touch, then the checker shall reject it.
- [x] **FLOW-008**: In a case pattern, a plain name shall fit and name the field of that name, `field: pattern` shall fit that field against the pattern, and fields not listed shall fit anything.
- [x] **FLOW-009**: Where a case has exactly one field, the checker shall accept one pattern without a field name for it.
- [x] **FLOW-010**: If a pattern for a case with two or more fields holds a name that is not one of its fields, or a pattern other than a plain name without a field name before it, then the checker shall reject it.
- [x] **FLOW-011**: `[]` shall fit an empty list, `[a, b]` a list of exactly as many items as it has patterns, and `[a, ..rest]` a list of at least as many items as it has patterns before `..`, naming the list of the others `rest`, or dropping it for `.._`.
- [x] **FLOW-012**: If `..` in a list pattern is not last, then the checker shall reject it.
- [x] **FLOW-013**: `A | B` shall fit what either pattern fits. If either makes a name, then the checker shall reject it.
- [x] **FLOW-014**: `pattern as name` shall fit what the pattern fits and name the whole value.
- [x] **FLOW-015**: When a branch has `if condition` and its pattern fits but the condition does not hold, the program shall go on to the next branch.
- [x] **FLOW-016**: If some value of the matched type fits no branch, counting no branch that has a condition, then the checker shall reject the `match` and show such a value.
- [x] **FLOW-017**: If a `match` on a number has no branch that fits anything, or a `match` on a list has neither such a branch nor both `[]` and a branch of the shape `[name, ..rest]`, then the checker shall reject it.
- [x] **FLOW-018**: If no value can reach a branch because earlier branches without conditions fit all that it fits, then the checker shall reject it.
- [x] **FLOW-019**: The checker shall accept one statement or a block after `=>`, and `{}` there as a branch that does nothing. If an empty block stands anywhere else, then the checker shall reject it.
- [x] **FLOW-020**: The checker shall accept an error in a `match` on an expression that can fail, written as a case with its values fitted by name.
- [x] **FLOW-021**: If a `match` on an expression that gives no value has a branch that is not for an error, then the checker shall reject it.

- [x] **FLOW-022**: A `match` on a type with cases shall read which case it is once, whatever the number of branches.
- [x] **FLOW-023**: A `match` on a text shall compare the letters only of fixed texts that have the text's length.

## Repeating

- [x] **FLOW-030**: `for name in collection` shall run its block once for each item: of a list in order, of a map or set in the order added, of a range from its start upward, and of a queue as items are taken.
- [x] **FLOW-031**: Where `for` has two names, the first shall be the position from 0 and the second the item for a list, and the key and the value for a map. If it has two names for anything else, then the checker shall reject it.
- [x] **FLOW-032**: When code inside a `for` gives a new value to the variable the collection came from, the loop shall still go through the collection as it was when the loop began.
- [x] **FLOW-033**: If `for` is given a `Text`, then the checker shall reject it and name `characters`.
- [x] **FLOW-034**: If `for` goes through something that can fail part way without `try` after `in`, then the checker shall reject it. When a step fails under that `try`, the loop shall end and the function give back the error.
- [x] **FLOW-035**: `while` shall test its condition before each turn and end when it does not hold.
- [x] **FLOW-036**: `break` shall end the nearest loop around it and `continue` start that loop's next turn. If either stands outside a loop, or inside a function value whose loop is outside it, then the checker shall reject it.
- [x] **FLOW-037**: If a `for` or `while` stands where a value is expected, then the checker shall reject it.

## Leaving a function

- [x] **FLOW-040**: When `return` runs, the function or function value it stands in shall end and give back that value.
- [x] **FLOW-041**: If `return` stands where its value would be the function's result anyway, then the checker shall reject it.
- [x] **FLOW-042**: If `return` gives a value of another type than the function's result, a value where the function gives none, or none where it gives one, then the checker shall reject it.
- [x] **FLOW-043**: If a function can lead back to itself through its calls and is not marked `recursive`, or is marked and cannot, then the checker shall reject it, and in the first case suggest a loop.
- [x] **FLOW-044**: If a circle of calls remains when every function with an `ends` line is taken away, or a function with an `ends` line has no path that ends without calling back into its circle, then the checker shall reject it.
- [x] **FLOW-046**: When a function's call to itself is the last thing it does, with no `with` block open, the program shall run it as a loop, using no more call space however often it repeats.
- [x] **FLOW-047**: `lidra intent` shall list every `ends` line with its function and text.
- [x] **FLOW-045**: If code follows, in the same block, a statement that always leaves by `return`, `break`, `continue`, `fail` or `bug`, then the checker shall reject it.

## Cleaning up

- [x] **FLOW-050**: When the block of a `with` ends, the program shall close what the `with` named, the last opened first.
- [x] **FLOW-051**: When a `with` block is left by `return`, `break`, `continue`, an error, a stopped task or a bug, the program shall close what it named before going on.
- [x] **FLOW-052**: If a value that must be closed is named by `const` or `var`, or put in a record, list, map or queue, then the checker shall reject it.
- [x] **FLOW-053**: If a function whose result must be closed is called anywhere but at the head of a `with` or as the result of another such function, then the checker shall reject it.
- [x] **FLOW-054**: The checker shall treat a `with` as an expression that can fail with every error its opening and its closing can give back.
- [x] **FLOW-055**: When both the block of a `with` and the closing give back an error, the `with` shall give back the block's.
- [x] **FLOW-056**: A `with` shall give the value of its block.
- [x] **FLOW-057**: If a value named by a `with` is used after its block has ended, then the program shall treat it as a bug.

## When something should be impossible

- [x] **FLOW-060**: When `bug "why"` runs, the program shall treat it as a bug (ERR-022, ERR-023) and show the reason.
- [x] **FLOW-061**: The checker shall accept `bug` wherever a value of any type is expected.
- [x] **FLOW-062**: If a `bug` has no reason, or an empty one, then the checker shall reject it.
- [x] **FLOW-063**: `lidra intent` shall list every `bug` with its line and reason.
