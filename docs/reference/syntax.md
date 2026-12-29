# Syntax

Every form that Lidra has, on one page. Find the thing you want to write, read its rule, copy its example. Everything here works today.

- [How to read a rule](#how-to-read-a-rule)
- [All the words](#all-the-words)
- [A file](#a-file)
- [Reasons](#reasons)
- [Imports](#imports)
- [Functions](#functions)
- [Types, errors and fixed values](#types-errors-and-fixed-values)
- [Apps and views](#apps-and-views)
- [Lines](#lines)
- [Values](#values)
- [Which sign goes first](#which-sign-goes-first)
- [Choosing and grouping](#choosing-and-grouping)
- [Patterns](#patterns)
- [Tests](#tests)
- [Tests files](#tests-files)
- [Names, numbers and text](#names-numbers-and-text)
- [Files beside your code](#files-beside-your-code)

## How to read a rule

A rule has a name, a colon, and what you may write.

| In a rule | Means |
| --- | --- |
| `'goal'` | Type exactly this |
| `block` | Another rule on this page |
| `Name` | A name with a capital: `Order` |
| `name` | A name with a small letter: `total` |
| `word` | Any name, even one of Lidra’s own words |
| `text` | Words in quotes: `"Hello"` |
| `x?` | You can leave it out |
| `x*` | None, one or many |
| `x+` | One or many |
| `x \| y` | One or the other |
| `( )` | Belongs together |

## All the words

| For | Words |
| --- | --- |
| Reasons | `goal` `rule` `choice` `keeps` |
| Files | `module` `app` `import` `export` `as` |
| Making things | `fn` `type` `error` `const` `var` `test` |
| Apps and views | `state` `action` `view` `keyed` |
| Choosing | `if` `else` `match` `is` |
| Repeating | `for` `in` `while` `break` `continue` `to` `until` |
| Errors | `fails` `fail` `try` `bug` |
| Leaving, and calling itself | `return` `recursive` `ends` |
| Opening, and doing at once | `with` `together` |
| Yes or no | `true` `false` `and` `or` `not` |

Those 44 are Lidra’s own, so they can’t be names. The words below are special only in the place where they belong, so you can still use them as names.

| Where | Words |
| --- | --- |
| After `import`, or an app’s name | `from` `file` `js` `python` `module` `rust` `go` `c` `java` `lidra` `on` |
| Under an import | `access` `none` `everything` `unsafe` `real` `device` |
| Functions and types | `shared` `include` `untested` `value` |
| Tests | `after` `typing` `asking` `doing` `shows` `any` `skipped` `speed` |
| Tests files | `tests` `mock` `at` `like` `step` `swap` |

[Find a word](find-a-word.md) says what each one does.

## A file

```
file      : goal+ (module | app) import* item*
module    : 'module' Name 'for' Name
app       : 'app' Name 'for' Name ('on' name (',' name)*)? state*
item      : 'export'? thing | test | speed
thing     : function | action | view | type | error | constant
```

```
goal Tea "Tell people what their tea costs."

module Tea for Tea

const vat = 0.2

export fn price(tea: Decimal) -> Decimal { tea * (1 + vat) }
test price(2) == 2.4
```

The file is named after its module or app: `tea.lid` holds `Tea`.

## Reasons

```
goal      : 'goal' Name ('in' Name)? text promise*
promise   : ('rule' | 'choice') name text
why       : ('goal' text)? promise*
pick      : 'choice' name text
keeps     : 'keeps' reason (',' reason)*
reason    : (Name '.')? name
```

```
goal Fees "Tell a library what each reader owes."
  rule top_fee "One book never costs more than 5."
  choice whole_days "Counts whole days. Hours lost: the desk writes down only dates."

module Fees for Fees

const each = 0.25
  choice quarter "The desk has only quarters."

export fn fee(days: Int) -> Decimal
  goal "What one late book costs its reader."
  keeps top_fee, whole_days
{
  (each * days).within(low: 0, high: 5)
}
```

`goal` stands at the top of a file. `why` stands on a function, action, view or type. `pick` stands under a `const`, `var` or `state`, two spaces further in. A tests file has none of them. [The language](the-language.md) says what each reason is for.

## Imports

```
import    : 'import' one (',' one)* 'from' source
          | 'import' 'view' Name inputs 'from' 'file' text 'for' Name device*
device    : 'device' text text
one       : (name | Name) ('as' (name | Name))?
source    : Name | 'file' text | library
library   : ('js' | 'rust' | 'go' | 'c' | 'java') text 'for' Name about*
          | ('python' | 'lidra') text ('module' text)? 'for' Name about*
about     : 'access' ('none' | 'everything' text | Name (',' Name)*)
          | 'unsafe' text
          | 'together'
          | 'test' 'real' text
          | 'error' (name | Name | text) 'as' Name
          | 'rule' name text
```

```
import Order, total as order_total from Orders
import logo from file "logo.png"
import slugify from js "slugify" for Addresses
  access none
```

Each `about` line stands under its import, two spaces in.

`import view` brings a view that JavaScript draws. Each `device` line stands under it, two spaces in: first the device’s name, then the reason.

## Functions

```
function  : 'recursive'? 'fn' name generics? inputs gives? clauses block
inputs    : '(' (input (',' input)*)? ')'
input     : 'shared'? name ':' kind ('=' value)?
gives     : '->' kind
clauses   : fails? why keeps? ends? untested?
fails     : 'fails' error_name (',' error_name)*
error_name : Name ('.' (Name | name))?
ends      : 'ends' text
untested  : 'untested' text
generics  : '<' generic (',' generic)* '>'
generic   : Name (':' Name ('+' Name)*)?
block     : '{' line* '}'
```

```
fn largest<T: Ordered>(items: List<T>, start: T) -> T {
  var best = start
  for item in items { if item > best { best = item } }
  best
}

recursive fn countdown(n: Int) -> List<Int>
  ends "At zero."
{
  if n <= 0 { [0] } else { countdown(n - 1).add(n) }
}
```

The clauses always come in this order: `fails`, `goal`, then `rule` and `choice`, `keeps`, `ends`, `untested`. If there is more than `fails`, the `{` starts its own line.

## Types, errors and fixed values

```
type      : 'type' Name generics? why keeps? (record | cases | named)
record    : '{' (include | field)* check* '}'
include   : 'include' Name ','?
field     : name ':' kind ','?
cases     : '=' '|'? case ('|' case)*
case      : Name inputs?
named     : ':' kind text? pick* check*
check     : 'rule' name text block
kind      : Name ('<' kind (',' kind)* '>')? | fn_kind
fn_kind   : 'fn' '(' (fn_input (',' fn_input)*)? ')' gives? fails?
fn_input  : 'shared'? (name ':')? kind
error     : 'error' Name inputs? text
constant  : 'const' name (':' kind)? '=' value pick*
```

```
type Trip {
  from_day: Int
  to_day: Int
  rule in_order "A trip never ends before it starts." { from_day <= to_day }
}

type Payment = Cash | Card(last4: Text)

type Percent: Int "A share of 100."
  rule in_range "From 0 to 100." { value >= 0 and value <= 100 }

error TooFar(days: Int) "{days} days is too long."

const longest: Int = 30
```

## Apps and views

```
state     : 'state' name ':' kind '=' value pick*
action    : 'action' name inputs gives? clauses block
view      : 'view' Name generics? inputs clauses view_block
view_block : '{' state* action* line* '}'
```

```
app Counter for Counter
  state count: Int = 0

action add(more: Int) { count += more }

view Tally(count: Int, names: List<Text>) {
  state open: Bool = false
  action flip() { open = not open }

  Column {
    Button(label: "Names", press: flip())
    Words("Count: {count}")
    if open {
      for name in names keyed name { Words(name) }
    }
  }
}
```

An `action` stands beside an app’s functions, or at the top of a view.

## Lines

What can stand on a line of its own inside `{ }`.

```
line      : ('const' | 'var') name (':' kind)? '=' value pick*
          | 'for' name (',' name)? 'in' 'try'? value ('keyed' value)? block
          | 'while' value block
          | value change
          | value ('keyed' value)? block?
change    : ('=' | '+=' | '-=' | '*=' | '/=') value
```

```
const prices = [4, 5]
var sum = 0
for place, price in prices { sum += price * place }
while sum > 3 { sum -= 1 }
```

A new line ends a statement, so there is no `;`. `keyed`, and a block after a value, are for views only.

## Values

```
value     : 'try' value
          | 'fail' use
          | 'bug' text
          | 'return' value?
          | 'break' | 'continue'
          | if | match | with | together
          | yes_or_no ('else' value)?
use       : basic ('.' word | given | '[' value ']')*
given     : '(' (one_given (',' one_given)*)? ')'
one_given : (word ':')? 'shared'? value
basic     : number | text | 'true' | 'false'
          | map | list | small_fn | name | Name
          | '(' value ')'
list      : '[' (value (',' value)*)? ']'
map       : '[' ':' ']' | '[' pair (',' pair)* ']'
pair      : value ':' value
small_fn  : 'fn' '(' (small_in (',' small_in)*)? ')' block
small_in  : 'shared'? name (':' kind)?
```

```
const stock = ["tea": 4, "milk": 2]
const teas = stock["tea"] else 0
const doubled = [1, 2, 3].map(fn(n) { n * 2 })
```

With two or more inputs, name each value: `price(tea, count: 2)`.

## Which sign goes first

The bottom row is worked out first. Parentheses change that.

```
yes_or_no : not_this (('and' not_this)+ | ('or' not_this)+)?
not_this  : 'not' not_this | compare
compare   : range ('is' pattern | ('==' | '!=' | '<' | '<=' | '>' | '>=') range)?
range     : sum (('to' | 'until') sum)?
sum       : product (('+' | '-') product)*
product   : minus (('*' | '/') minus)*
minus     : '-' minus | use
```

```
const fair = (low < n and n < high) or n == 0
const total = 2 + 3 * 4
```

- `and` and `or` can’t mix without parentheses.
- Comparisons don’t chain: write `0 < n and n < 10`.

## Choosing and grouping

```
if        : 'if' value block ('else' (if | block))?
match     : 'match' value '{' branch* '}'
branch    : pattern ('if' value)? '=>' (block | line)
with      : 'with' name '=' value (',' name '=' value)* block
together  : 'together' block
```

```
const size = if n > 9 { "big" } else { "small" }

const said = match payment {
  Cash => "Paid in cash"
  Card(last4) if last4 == "0000" => "A test card"
  Card(last4) => "Card ending in {last4}"
}
```

All of these give a value, so they can stand after `=`.

## Patterns

What stands before `=>`, and after `is`.

```
pattern   : lone ('|' lone)* ('as' name)?
lone      : digits (('to' | 'until') digits)?
          | text | 'true' | 'false' | '_'
          | '(' pattern ')'
          | '[' (pattern (',' pattern)*)? ','? ('..' (name | '_'))? ']'
          | error_name ('(' (part (',' part)*)? ')')?
          | name
part      : (name ':')? pattern
digits    : '-'? number
```

| Pattern | Fits |
| --- | --- |
| `1 to 9` | A number in that range |
| `"add {title}"` | A text of that form, and names the rest |
| `[first, ..rest]` | A list with at least one item |
| `Card(last4)` | That case, and names what it holds |
| `Cash \| Card(_)` | Either one |
| `other` | Anything, and names it |
| `_` | Anything |

## Tests

```
test      : 'test' (reason ':')? skipped? claim
          | 'test' reason skipped claim
          | 'test' name block
skipped   : 'skipped' text ':'?
claim     : 'after' list value
          | 'typing' list 'shows' value
          | 'asking' list 'shows' value
          | 'doing' value 'shows' value
          | 'for' 'any' any (',' any)* block
          | block
          | value ('fails' error_name given?)?
any       : name (':' kind)? ('in' value)?
speed     : 'speed' text block
```

```
test price(2) == 2.4
test top_fee: fee(90) == 5
test checked(31) fails TooFar
test after [add(2)] count == 2
test for any n in 1 to 100 { n * 2 > n }
```

## Tests files

Long tests live in `tea.tests.lid`, beside `tea.lid`. These forms stand only there.

```
tests_file : 'tests' 'for' Name tests_import* tests_item*
tests_import : 'import' one (',' one)* 'from' ('tests' Name | Name)
tests_item : 'export'? (mock | test_fn) | function | type | error | constant | test | speed
test_fn   : 'test' function
mock      : 'mock' Name ('at' text ('like' text)? | 'for' ('js' | 'rust' | 'python' | 'go' | 'c' | 'java') text ('module' text)?) '{' state* mocked* '}'
mocked    : 'action' (Name '.')? name inputs gives? clauses block
step      : 'step' text block
swap      : 'swap' (name | ('js' | 'rust' | 'python' | 'go' | 'c' | 'java') text ('module' text)?) 'with' value text?
```

```
tests for Tea

mock Bank at "https://bank.example.com" {
  state calls: Int = 0

  action answer(_: Request) -> Answer {
    calls += 1
    Answer.text("paid")
  }
}

test {
  const bank = Bank()
  swap price with fn(_) { 4.50 } "Prices change every day."

  step "Ann buys a tea" { price(2) == 4.50 }
  bank.calls == 0
}
```

A `step` or a `swap` is a line of a test.

## Names, numbers and text

| Form | Looks like |
| --- | --- |
| `name` | `total`, `first_day`. A small letter first, then letters a to z, digits and `_` |
| `Name` | `Order`. A capital first. For goals, modules, apps, types, cases, errors and views |
| `number` | `42` `1_000_000` `0.25` `1.5e9` `0xFF` `0b1010` |
| `text` | `"Hello, {name}"`. A value goes in the braces |
| Text over several lines | `"""` on a line of its own before and after |
| Special letters in text | `\n` `\t` `\r` `\"` `\\` `\{` `\}` `\u{1F600}` |

There are no comments. A note goes in a `goal`, `rule` or `choice`, where Lidra checks it.

## Files beside your code

Lidra writes both of these for you. You only read them, or correct a line.

`packages.lid` lists the libraries and their versions:

```
packages for Address
  needs node 22.24
  js "slugify" 1.6.9
  rust "regex" 1.13.2
    features "perf", "std"
```

To share your own code, you add a `publishes` line. [Other languages](other-languages.md) shows it.

`typings/slugify.js.types.lid` says what a library takes and gives:

```
typings for js "slugify"

fn slugify(string: Text, options { lower: Bool, strict: Bool }) -> Text
```

In typings for a Rust or Java library, two dots mark a function of the type itself: `fn Version..parse(text: Text) -> Version`. Your program still calls `Version.parse(...)`.

In typings for a Go library, `type Image from "image"` says that the type belongs to another Go package.

In typings for a Python, Java or JavaScript library, a name in quotes says what the library calls it: `fn size_of_text "size"(it: Text) -> Text`. So one function can have a second form.

[Other languages](other-languages.md) explains these files.
