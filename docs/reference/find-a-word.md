# Find a word

Every word of the language, from A to Z.

| Word | Does | Looks like |
| --- | --- | --- |
| `access` | Says what a library may reach | `access Files` |
| `action` | The only thing that changes an app’s state | `action more() { count += 1 }` |
| `after` | Tests the state after some actions | `test after [more()] count == 1` |
| `ai`, `guess` | Marks a typings line that isn’t certain | `guess` |
| `and`, `or`, `not` | Join yes-or-no questions | `a and not b` |
| `Any` | A library value whose type nobody knows | `Any.read(answer)` |
| `app` | A program that remembers | `app Todo for Todo` |
| `as` | Gives an import or an error another name | `import Order as OldOrder from Archive` |
| `asking` | Tests the tools an app gives to AI agents | `test asking [add("Emma")] shows ["Emma"]` |
| `break` | Leaves a loop | `break` |
| `builds` | Lists what `lidra build` makes, in `project.lid` | `builds native, page` |
| `bug` | Says something can’t happen | `else bug "Never empty."` |
| `choice` | A decision, and what lost | `choice in_order "..."` |
| `const` | A name that never changes | `const tea = 2.50` |
| `continue` | Skips to the next turn of a loop | `continue` |
| `device` | Lets a view drawn by JavaScript ask for a camera and so on | `device "camera" "To see the door."` |
| `doing`, `shows` | Tests a screen | `test doing [Press("Add")] shows ["Milk"]` |
| `else` | Otherwise, also when something is missing | `name else "guest"` |
| `ends` | Says why a recursive function stops | `ends "At a number."` |
| `error` | Makes a kind of error | `error AtZero "It is already zero."` |
| `exactly` | Takes only that runtime version | `needs node 22.24 exactly` |
| `export` | Lets other files use it | `export fn total(...)` |
| `fail` | Gives back an error | `fail AtZero` |
| `fails` | Lists the errors a function can give | `-> Int fails BadLine` |
| `fn` | A function | `fn label(count: Int) -> Text` |
| `for` | Repeats for each one | `for name in names { ... }` |
| `for any` | Tests many made-up values | `test for any count: Int { ... }` |
| `freed by` | Says how to let go of something a library holds | `type Database freed by close` |
| `from` | Where an import comes from | `import total from Orders` |
| `goal` | Why this part exists | `goal Hello "Greet someone."` |
| `if` | Chooses | `if done { ... } else { ... }` |
| `import` | Uses something from another file or library | `import slugify from js "slugify" for Blog` |
| `import view` | Brings a view that JavaScript draws | `import view Stars(...) from file "stars.js" for Review` |
| `in` | Goes with `for`, and puts a goal under another | `goal Receipts in Shop` |
| `include` | Builds a type from a shared part | `include Dated` |
| `is` | Asks which kind something is | `payment is Card` |
| `jobs`, `work` | Slow work a screen needs going on | `screen.run(Front, jobs, work)` |
| `keeps` | Links code to a rule or choice | `keeps adds_up` |
| `keyed` | Tells rows of a list apart | `for task in tasks keyed task.id` |
| `like` | Holds a mock to a recording | `mock Bank at "https://..." like "bank" { ... }` |
| `Locked` | One value every job may change | `Locked(start: 0, why: "...")` |
| `match` | Picks by shape, with every case answered | `match payment { ... }` |
| `mock` | A stand-in for a service, a library, files and so on, in a test | `mock Bank at "https://..." { ... }` |
| `module` | Names a file with no app | `module Bill for Bill` |
| `needs` | The runtime version a program wants | `needs node 22.24` |
| `None`, `Some` | Missing, and there | `Some("note")` |
| `on` | Where an app runs | `app Helper for Helper on terminal` |
| `own` | Your correction to a library’s types | `own "It gives back a list."` |
| `project` | Starts the project's file | `project Shop` |
| `Pool`, `Ref` | Let things point at each other | `Pool<Station>`, `Ref<Station>` |
| `Queue` | Hands things from one job to another | `Queue(limit: 10)` |
| `Recording` | The saved answers of a real service, for a test | `Recording(name: "bank", at: "https://...")` |
| `recursive` | Marks a function that calls itself | `recursive fn worth(...)` |
| `return` | Leaves a function early | `return None` |
| `rule` | Must always hold | `rule adds_up "..."` |
| `saved` | A saved result to compare with | `test receipt(sample) == saved("receipt")` |
| `scripts` | Lets a package run its install script | `scripts "It fetches the native part."` |
| `shared` | Lets a function change your variable | `add_line(basket: shared mine, line: tea)` |
| `skipped` | Leaves a test out, and says why | `test paid_once skipped "why" { ... }` |
| `speed` | Times some code | `speed "a year of orders" { totals(year) }` |
| `state` | What an app or view remembers | `state count: Int = 0` |
| `step` | A named part of a long test | `step "Ann presses Pay" { ... }` |
| `swap` | Replaces a function or library in a test | `swap price_today with fn(_) { 4.50 } "why"` |
| `test` | Proves something | `test label(1) == "item"` |
| `test real` | Lets tests call the real library | `test real "It only reads the clock."` |
| `test fn` | A function that only tests can call | `test fn dinner(people: Int) -> List<Int> { ... }` |
| `tests for` | Starts a file of long tests | `tests for Bill` |
| `to`, `until` | A range, with and without its last number | `1 to 10`, `0 until 10` |
| `together` | Does things at the same time | `together { ... }` |
| `try` | Passes an error on | `const days = try read_days(line)` |
| `type` | Your own kind of data | `type Payment = Cash \| Card(last4: Text)` |
| `typing` | Tests an app with typed commands | `test typing ["2"] shows ["2"]` |
| `typings for` | Starts a library’s typings file | `typings for js "slugify"` |
| `unsafe` | Runs a library with no crash safety | `unsafe "Runs for every frame."` |
| `untested` | Says why some code can’t be tested | `untested "why"` |
| `var` | A name that can change, inside a function | `var total = 0` |
| `view` | Something shown on a screen | `view Front(todo: Todo) { ... }` |
| `while` | Repeats as long as it is true | `while left > 0 { ... }` |
| `with` | Opens something, and always closes it | `try with file = files.open(name) { ... }` |
| `_` | A value you don’t need | `_ => "many"` |

Types such as `List` are on The language and Standard library. Buttons and looks are on Screens.
