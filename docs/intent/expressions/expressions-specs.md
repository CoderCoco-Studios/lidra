# Expressions specs

Design: [expressions-design.md](expressions-design.md). "Reject" means report a
problem and not run the program. All are in phase 3.

## Values written in code

- [x] **EXPR-001**: The checker shall read a whole number written with `_` between digits, in hexadecimal after `0x` or in binary after `0b`, and a number with a decimal point or with an exponent after `e`.
- [x] **EXPR-002**: The program shall read `\t`, `\r` and `\u{...}` in a text as a tab, a carriage return and the Unicode character with that hexadecimal number.
- [x] **EXPR-003**: When a text is written between `"""` marks, the program shall take the lines between the line of the opening marks and the closing marks as the text, and drop the spaces that all of those lines share at their start.
- [x] **EXPR-004**: If braces in a text hold an expression that can fail, or one that contains a quote or a brace, then the checker shall reject it.
- [x] **EXPR-005**: If `[]`, `[:]` or `None` stands where neither its place nor a type on its name says its type, then the checker shall reject it and ask for a type on the name.
- [x] **EXPR-006**: The range `a to b` shall hold every whole number from `a` up to and including `b`, and `a until b` every one from `a` up to but not including `b`.

## Operators

- [x] **EXPR-010**: The checker shall group operators in this order, tightest first: `.`, calls and lookups; unary `-`; `*` and `/`; `+` and `-`; `to` and `until`; the six comparisons and `is`; `not`; `and` and `or`; `else`.
- [x] **EXPR-011**: The checker shall group several of `*` and `/`, or several of `+` and `-`, from left to right.
- [x] **EXPR-012**: If two comparisons, or two of `to` and `until`, follow one another without parentheses, then the checker shall reject them, and for comparisons suggest joining them with `and`.
- [x] **EXPR-013**: If `and` and `or` stand at one level without parentheses, then the checker shall reject them.
- [x] **EXPR-014**: When the left side of `and` is false or the left side of `or` is true, the program shall not work out the right side.
- [x] **EXPR-015**: If `not`, `and`, `or`, or the condition of an `if` or `while` is given a value that is not a `Bool`, then the checker shall reject it.
- [x] **EXPR-016**: If `+`, `-`, `*` or `/` is given a value that is not a number, then the checker shall reject it, except for the sums with lengths of time and moments in TIME-003, and for `+` between texts suggest braces.
- [x] **EXPR-017**: If code uses `&&`, `||`, `!`, `%`, `**`, `++`, `--`, `? :`, `??`, `&`, `^`, `~`, `<<` or `>>` as an operator, then the checker shall reject it and name Lidra's form.
- [x] **EXPR-018**: `a.quotient(b)` shall give the whole-number quotient cut toward zero, and `a.remainder(b)` the remainder with the sign of `a`.

## Words that take a whole expression

- [x] **EXPR-020**: If `try`, `fail`, `bug`, `if` or `match` stands where an expression does not start, then the checker shall reject it and suggest parentheses.
- [x] **EXPR-021**: If a `try` covers nothing that can fail, or stands where another `try` already covers it, then the checker shall reject it.

## When there is nothing

- [x] **EXPR-030**: When the left side of `else` is `Some(value)`, the expression shall give that value and the program shall not work out the right side.
- [x] **EXPR-031**: When the left side of `else` is `None`, the program shall work out the right side, and give its value or leave as it says.
- [x] **EXPR-032**: If the left side of `else` is not an `Option`, or the right side is neither a value of the type inside it nor `fail`, `bug`, `return`, `break` or `continue`, then the checker shall reject it.
- [x] **EXPR-033**: The checker shall group several `else` operators from right to left.
- [x] **EXPR-034**: If the `else` of an `if` is followed by anything but `{` or `if`, then the checker shall reject it.

## Fitting a pattern

- [x] **EXPR-040**: `value is pattern` shall give `true` when the value fits the pattern and `false` otherwise.
- [x] **EXPR-041**: Where `is` stands in the condition of an `if` or `while`, alone or joined by `and`, the checker shall let the names its pattern makes be used after that `and` and in the block of the condition.
- [x] **EXPR-042**: If a pattern after `is` makes a name and the `is` stands under `not`, beside `or`, or outside the condition of an `if` or `while`, then the checker shall reject it.

## Comparing

- [x] **EXPR-050**: `==` shall give `true` when both sides have the same contents, all the way down, and `!=` the opposite.
- [x] **EXPR-051**: If `==` or `!=` is given a value that is not data or that holds a `Float`, then the checker shall reject it, and for `Float` suggest `near`.
- [x] **EXPR-052**: If `<`, `<=`, `>` or `>=` is given anything but two numbers, two texts, two values of one named type made from a number or text, or two of a type in TIME-002, then the checker shall reject it.
- [x] **EXPR-053**: The program shall order two texts by their Unicode code points, the first difference deciding and a shorter text coming before a longer one it starts.

## Changing a name's value

- [x] **EXPR-060**: If the left side of `=`, `+=`, `-=`, `*=` or `/=` is not a `var`, a state inside an action, or a part of either, then the checker shall reject it.
- [x] **EXPR-061**: If `=`, `+=`, `-=`, `*=` or `/=` stands anywhere but as a statement of its own, then the checker shall reject it.
- [x] **EXPR-062**: If `/=` is used with a divisor the checker cannot see is not zero, then the checker shall reject it and suggest `=` with `try`.
- [x] **EXPR-063**: The formatter shall write `n = n + 1` as `n += 1`, and likewise for `-` and `*`, and for `/` when the divisor is a written number other than zero.

## Calls

- [x] **EXPR-070**: The checker shall accept a call to a function or action, and the making of a record, case, error or `View`, with its values in the order declared, each with its parameter's name.
- [x] **EXPR-071**: If a call to something with two or more parameters that must be given leaves out a name, and the value there is not a name spelled like its parameter, then the checker shall reject it and show the call with its names.
- [x] **EXPR-072**: If a parameter that has a value to use when none is given is given one without its name, then the checker shall reject it.
- [x] **EXPR-073**: If a named value stands out of the declared order, or names a parameter that does not exist or already has a value, then the checker shall reject it.
- [x] **EXPR-074**: Where exactly one parameter must be given, the checker shall accept its value without a name.
- [x] **EXPR-075**: When a call leaves out a parameter that has a value to use when none is given, the program shall use that value.
- [x] **EXPR-076**: If such a parameter stands before one without such a value, or its value is not known while building, then the checker shall reject it.
- [x] **EXPR-077**: The formatter shall write a named value whose value is a name spelled the same as that name alone.
- [x] **EXPR-078**: If a program's own function is called with a dot after a value, and no field of that value holds a function of that name, then the checker shall reject it and suggest `function(value)`.

## Functions as values

- [x] **EXPR-080**: The checker shall accept `fn(names) { body }` where a function is expected, taking the parameter types from that place, and a named function given by its name alone.
- [x] **EXPR-081**: If a function value's parameter types are neither written nor given by its place, then the checker shall reject it.
- [x] **EXPR-082**: The checker shall work out a function value's result and the errors it can give back from its body.
- [x] **EXPR-083**: If a function value uses a `var`, a state, or the name it is being given to, then the checker shall reject it.
- [x] **EXPR-084**: When a function value is called, the names it uses from around it shall have the values they had when it was made.
- [x] **EXPR-085**: If a function type with two or more parameters leaves them unnamed, or a call through such a type leaves out a name as EXPR-071 says, then the checker shall reject it.

## Lines

- [x] **EXPR-090**: The checker shall end a statement at a line break, unless the break is inside `( )` or `[ ]`, or the next line starts with `.` or `|`.
- [x] **EXPR-092**: If a `{` that opens a block is not on the line of what it belongs to, other than after a function's `fails` or `keeps` lines, then the checker shall reject it.
- [x] **EXPR-094**: The checker shall accept `const _ = expression`, work the expression out, and drop its value.
