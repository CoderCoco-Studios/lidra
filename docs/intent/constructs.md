# Every construct, and Lidra's answer

This shows that the designs leave no gap by accident. The first part lists what
programming languages offer. The second takes every keyword of seven languages and
says where its job went.

| Status | Means |
|---|---|
| Works | Built |
| Phase 6, Phase 11 | Designed, and built in that phase |
| Done another way | Lidra has no such construct because another covers it |
| Left out | On purpose |

## Expressions

Design: [expressions-design.md](expressions/expressions-design.md).

| Elsewhere | Lidra | Status |
|---|---|---|
| Whole and decimal numbers | `42`, `0.1`, `1_000_000`, `0xFF`, `0b1010`, `1.5e9` | Works |
| Text with values inside | `"Hello, {name}"` | Works |
| Text over several lines | `"""` marks | Works |
| Escapes in text | `\n`, `\t`, `\u{1F600}` and five more | Works |
| List, map and set values | `[1, 2]`, `["a": 1]`, `Set([1, 2])` | Works |
| Ranges | `1 to 10`, `0 until 10` | Works |
| Plus, minus, times, divide | `+` `-` `*` `/` | Works |
| Unary minus | `-n` | Works |
| Unary not | `not done` | Works |
| And, or | `and`, `or`, stopping early | Works |
| Equal, not equal | `==` `!=`, by contents | Works |
| Less, greater | `<` `<=` `>` `>=` | Works |
| Ternary `a ? b : c` | `if a { b } else { c }` | Works |
| Missing-value operator `??` | `name else "guest"` | Works |
| Type and shape tests, `instanceof` | `payment is Card(last4)` | Works |
| Whole-number division | `n.quotient(2)` | Done another way |
| Remainder `%` | `n.remainder(2)` | Done another way |
| Powers `**` | `n.power(2)` | Done another way |
| Bitwise `& \| ^ ~ << >>` | `a.bit_and(b)` and others | Done another way |
| Assignment | `=` on a line of its own | Works |
| Compound assignment | `+=` `-=` `*=` `/=` | Works |
| Order of operations and parentheses | Nine levels; `and` with `or` needs parentheses | Works |
| Named values in a call | `resize(photo, width: 800, height: 600)`; always, unless there is only one | Works |
| Default values | `quality: Int = 80` | Works |
| Functions as values, lambdas, closures | `fn(order) { order.total }` | Works |
| Any number of parameters | Give a `List` | Done another way |
| Sorting by several keys, unstable sort | `sorted_by_each([rising(...), falling(...)])`, `stable: false` | Works |
| Method calls | On the standard library's types: `names.sorted()` | Works |
| Conversions and casts | Written out: `Int32(n)` | Works |
| Layout, indenting | One layout, applied by `lidra check` | Works |
| Dropping a value on purpose | `const _ = ...` | Works |
| Increment `++` | `n += 1` | Done another way |
| Optional chaining `?.` | `is`, `match`, or `else` | Done another way |
| Chained comparisons | `0 < n and n < 10` | Done another way |
| Semicolons, continuing a line | A line break ends a statement, unless in brackets or before a leading `.` or `\|` | Done another way |
| Assignment inside an expression | None. It hides a change | Left out |
| Comma operator | None | Left out |
| Two functions with one name | None. One name, one function | Left out |
| Giving your own types a `+` | Not at first | Left out |

## Control flow

Design: [flow-design.md](flow/flow-design.md).

| Elsewhere | Lidra | Status |
|---|---|---|
| If, else if, else | `if` ... `else if` ... `else` | Works |
| Switch, pattern matching | `match`, with every case required | Works |
| Patterns for cases, numbers and ranges | `Card(last4)`, `1 to 9`, `A \| B` | Works |
| Patterns for text | `"add {title}"` | Works |
| Patterns for lists | `[]`, `[first, ..rest]` | Works |
| Conditions on a branch | `pattern if condition` | Works |
| If with a pattern, `if let` | `if payment is Card(last4) { ... }` | Works |
| For each | `for order in orders` | Works |
| For with a counter | `for n in 1 to 10` | Works |
| For each with position or key | `for position, order in orders` | Works |
| While | `while n > 0` | Works |
| Endless loop | `while true` | Works |
| Break, continue | `break`, `continue` | Works |
| Early return | `return`, only for leaving early | Works |
| Recursion | `recursive fn`, with an `ends` line | Works |
| Raising and catching errors | `fail`, `fails`, `try`, `match` | Works |
| Finally, defer, closing files | `with file = ... { }` | Works |
| Assertions, unreachable code | `bug "why"` | Works |
| Do ... while | `while true` and `break` | Done another way |
| Labelled break | A function and `return` | Done another way |
| List comprehensions | `map` and `filter` | Done another way |
| Generators, `yield` | A list, or a `Queue` | Done another way |
| Empty statement, `pass` | `=> {}` in a `match`; not needed elsewhere | Done another way |
| Exceptions that jump | None. Errors are given back | Left out |
| Falling through to the next case | None | Left out |
| Goto | None | Left out |
| Tail calls | Become loops by themselves | Works |

## Data

Design: [data-design.md](data/data-design.md).

| Elsewhere | Lidra | Status |
|---|---|---|
| True or false | `Bool` | Works |
| Whole numbers, all sizes | `Int`, `Int8` to `UInt64` | Works |
| Decimal numbers | `Decimal`, exact | Works |
| Floating point | `Float`, `Float32` | Works |
| Text and characters | `Text` | Works |
| Raw bytes | `Bytes` | Works |
| Null | `Option`: `Some(x)` or `None` | Works |
| Arrays, lists | `List<T>` | Works |
| Maps, dictionaries | `Map<K, V>` | Works |
| Sets | `Set<T>` | Works |
| Structs, records, data classes | `type Order { ... }` | Works |
| Enums, tagged unions, sealed types | `type Payment = Cash \| Card(...)` | Works |
| Named types with rules | `type Email: Text` | Works |
| Records with rules | `rule not_empty "..." { lines.count > 0 }` | Works |
| Generics | `fn largest<T: Ordered>(...)` | Works |
| Limits on a generic type | `Data`, `Equal`, `Ordered` | Works |
| Generic over the errors of a function | `fn each<T, E>(do: fn(T) fails E) fails E` | Works |
| Changing one field | `order.note = ...`, `order.copy(...)` | Works |
| Changing one place in a list or map | `stock[item] = 12` | Works |
| Looking up by position or key | `list[0]`, `map[key]`, giving an `Option` | Works |
| Types that contain themselves | `Both(left: Sum, sign: Sign, right: Sum)` | Works |
| Working out types | For names inside a function | Works |
| Interfaces, traits, abstract classes | Cases, a record of functions, or `T: Part` | Done another way |
| Composition, embedding, mixins | `include Dated`, and `fn age<T: Dated>(...)` | Works |
| Tuples | A record with named fields | Done another way |
| Type aliases | A named type | Done another way |
| Any, dynamic, unknown | `Json`, for data of unknown shape. `Any`, for what a library gives, read before it is used | Done another way |
| Classes, `this`, constructors | Records, functions, and one app | Done another way |
| Inheritance, overriding | None | Left out |
| Private fields | None. A rule guards what matters | Left out |

## Doing things at once

Design: [together-design.md](together/together-design.md).

| Elsewhere | Lidra | Status |
|---|---|---|
| Several tasks at once | `together { ... }` | Works |
| The same work on many things | `photos.map_together(shrink)` | Works |
| Thread pools | Built in, with an optional `limit` | Works |
| Cancelling | By itself when a task fails or a time limit runs out | Works |
| Time limits | `clock.within(limit: 5.seconds, do: ...)` | Works |
| Channels, producer and consumer | `Queue<T>` | Works |
| Deadlock | A bug that names the lines | Works |
| Events, actors | An app's actions, one at a time | Works |
| Thread-local data | Names inside the task | Done another way |
| Async and await | None needed. Waiting is an ordinary call | Done another way |
| Locks, `synchronized`, atomics | Rarely needed. `Locked(start: ..., why: ...)` when data is too big to copy | Works |
| Splitting one big list between tasks | `cells.change_each_together(work)` | Works |
| Waiting on several channels, `select` | Not at first | Left out |
| Tasks nobody waits for | None. They hide their errors | Left out |

## Structure

Design: [structure-design.md](structure/structure-design.md).

| Elsewhere | Lidra | Status |
|---|---|---|
| Functions | `fn` | Works |
| Main | `fn main(terminal: system.Terminal, files: system.Files)` | Works |
| Exit code | `system.exit(2, saying: "...")` in a function that says `exits 2` | Works |
| Modules and files | One `module` or `app` in a file | Works |
| Import, export | `import total from Orders`, `export fn` | Works |
| Public and private | Private unless `export` | Works |
| Constants | `const` | Works |
| Variables that change | `var`, inside one function | Works |
| Program state | `app`, `state`, `action` | Works |
| State that is saved | `terminal.run(read, show, start: ..., save: ...)` | Works |
| Reasons in the code | `goal`, `rule`, `choice`, `keeps` | Works |
| Goals under goals | `module Receipts in Shop` | Works |
| Tests | `test`, beside the code | Works |
| Tests over many values | `for any order: Order` | Works |
| Test doubles, mocks | `system.Files.mock(...)` | Works |
| Coverage, mutation tests | `lidra cover`, and `--break` | Works |
| Files, network, time, chance | Access given to `main` | Works |
| Command-line words, environment | `system.Settings` | Works |
| Calling other languages | `import ... from js "name"` | Works |
| Comments | `goal`, `rule` and `choice` | Done another way |
| Functions inside functions | A function kept in a `const` | Done another way |
| Different code per system | Ask `system.Settings` while running | Done another way |
| A name that hides another | None. One name, one meaning | Left out |
| Global variables | None. State belongs to the app | Left out |
| Macros, preprocessor | None | Left out |
| Decorators, annotations | None | Left out |
| Reflection, `eval` | None | Left out |

## Memory

Design: [memory-design.md](memory/memory-design.md).

| Elsewhere | Lidra | Status |
|---|---|---|
| Freeing memory | Automatic, at the last use | Works |
| Copying | Only when somebody could notice | Works |
| Changing in place | Automatic, when nothing else holds it | Works |
| Running out of memory | A bug with a message | Works |
| Calling too deep | A bug with a message, at the same depth everywhere | Works |
| Compact storage | Small number types, side by side | Works |
| Garbage collector pauses | None | Done another way |
| Ownership, borrowing, lifetimes | Worked out by the compiler | Done another way |
| Weak references | None needed. Circles cannot happen | Done another way |
| Destructors | `with` | Done another way |
| Passing by reference, `&x`, `inout` | `shared basket`, for one call | Works |
| Pointers between things, graphs | `Ref` into a `Pool` | Works |
| Addresses, pointer arithmetic, manual freeing | None | Left out |
| Unsafe memory access | Only in a library, with `unsafe "reason"` | Left out |

## Screens

Designs: [screens-design.md](screens/screens-design.md), [looks-design.md](looks/looks-design.md), [motion-design.md](motion/motion-design.md), [drawing-design.md](drawing/drawing-design.md), [media-design.md](media/media-design.md), [layers-design.md](layers/layers-design.md).

| Elsewhere | Lidra | Status |
|---|---|---|
| Components | `view TaskRow(task: Task) { ... }` | Works |
| Markup mixed with code, JSX | Every line of a view that gives a `View` is shown, with `if`, `match` and `for` between | Works |
| Props | A view's inputs: data, a `View`, or a function that gives data or an `Action` | Works |
| Children, slots | A block after the call: `Row(gap: Small) { ... }` | Works |
| Fragments | Several lines in one view | Works |
| Conditional rendering | `if` and `match` in a view | Works |
| Rendering a list, keys | `for task in tasks keyed task.id`, always | Works |
| Resetting a component, `key` | `Player(clip) keyed clip.id` | Works |
| Event handlers, callbacks | An `Action` value: `press: add(2)` | Works |
| Handlers that take a value | `fn(Text) -> Action`: an action's name alone, or a function value | Works |
| Component state, hooks, `@State` | `state` and `action` lines at the top of a view; never saved, and listed with the app's | Works |
| Lifting state up, callbacks to a parent | A view's action gives back an `Action`, run in the same step | Works |
| State copied from props | Rejected. A view keeps only the change: `edited else task.title` | Works |
| Controlled inputs | The element owns its text, place or playhead; the view's value replaces it only when it says something different | Works |
| Effects, subscriptions, commands, loading | `jobs`, a function from the state to the work going on now, and `work` | Works |
| Live updates, WebSockets | A job whose `work` takes `tell` and sends an action for each message | Works |
| Routing, navigation, going back | State, a `match`, and `Page(title: ..., back: ...)` | Works |
| Error boundaries, toasts | A notice from the screen, with the failed action's words | Works |
| Accessibility labels, ARIA | A required `label`; assistive technology reads the tree that is drawn | Works |
| UI tests, snapshot tests | `test doing [Press("Add")] shows [...]` and `read()`, with nothing drawn | Works |
| Styles, CSS classes, styled components | A look: a list of traits, `[Fill(Panel), Corner(12)]`, named by the program and given as `look:` | Works |
| Pseudo-classes: hover, active, focus, disabled | Variants in a look: `Pressed([...])`, `Hovered([...])` | Works |
| Dark mode, themes, design tokens | `Dark([...])`, roles valued by a `Theme`, and `Tint(light: ..., dark: ...)` | Works |
| Media and container queries, breakpoints | `Narrow([...])` and `Roomy([...])`, by the width of the element's frame; `Hidden` for another arrangement | Works |
| Mixins, extending a style | `Like(card)` | Works |
| Color contrast checks | By the checker for looks written in the code, and by the mock screen in tests | Works |
| Fonts, images, assets | `import brand from file "Brand.ttf"`, packed into the program | Works |
| Canvas, SVG, charts | `Drawing(label: ..., draw: fn(room) { ... })`: shapes as data from a function of the room | Works |
| Hit areas, accessible charts | `Spot(label: ..., press: ..., shapes: ...)` and `Part(label: ..., shapes: ...)` | Works |
| Game loop, `requestAnimationFrame` | `frame:` on a drawing sends a `Tick` to an action of the view | Works |
| Video, audio, captions | `Video(...)` and `Sound(...)`, played by the platform; the player owns the clock | Works |
| Drag and drop | `Drag(label: ..., drop: ...)` and `Landing`; the layer follows the finger | Works |
| Elements, widgets | The standard library's: `Words`, `Button`, `Field`, `Row`, `Column`, `Page` and more | Works |
| Styled words and links in a paragraph | `Prose([Plain(...), Styled(...), Link(...)])` | Works |
| Keyboard shortcuts | `Shortcut(label: ..., keys: ..., press: ...)` | Works |
| Links into an app | `screen.run(opened: ...)` and `Page(address: ...)` | Works |
| Layout: flexbox, grid, overlap, sticky, fixed, absolute | `Row`, `Column`, `Grid`, `Stack`, `Scroll`, `Stick`, `Pinned` and `Placed` | Works |
| `z-index`, portals, popovers | `Sheet`, `Menu` and `Hint`, drawn above the page | Works |
| Left and right | `Start` and `End` | Works |
| Transitions, springs | `Moves(Spring(bounce: 0.2))` in a look; the layer runs every frame | Works |
| Enter and exit animation | `Entering([...])` and `Leaving([...])` | Works |
| Animated reordering | A keyed element with `Moves` slides to its new place | Works |
| Reduced motion | A fade by default; `Calm([...])` to say otherwise | Works |
| Clipboard, dropped and picked files | `Button(copies: ...)`, `Landing(given: ...)`, `Picker(given: ...)` | Works |
| Memo, `shouldComponentUpdate`, stable values | By itself: a view is worked out again only when its inputs or memory changed | Works |
| Virtual DOM, reconciliation | Changes to a tree of elements, sent to a layer as data | Works |
| HTML, the DOM, a browser | One layer among others. No view names it | Works |
| Shared-element animation | `Same(...)` | Works |
| Scroll-linked animation | `Tied(...)` | Works |
| Keyframes, timelines | `Stages([...])` | Works |
| Lottie | None in Lidra. A package, `packages/animation`, through `import view` | Works |
| WebGL, WebGPU, shaders | None in Lidra. A package, through `import view` | Works |
| Camera | None in Lidra. A package, `packages/camera`, through `import view` with a `device` line | Works |
| Microphone and other devices | A package, through `import view` with a `device` line | Works |
| Virtual lists | `Scroll(count: ..., seen: ...)`; the view builds the stretch in sight | Phase 11 |
| Native views, web views, embedding | `import view Chart(...) from file "chart.js"` | Works |
| Feature detection, `@supports` | None in code. `lidra check` says what each layer lacks | Done another way |
| Stores, reducers, messages | `app`, `state`, `action` | Works |
| Timers | A job | Done another way |
| Context, environment values | Inputs handed down; the theme for type and color | Done another way |
| Imperative calls: `play()`, `seek()`, `focus()`, `scrollTo()` | A value the element owns, replaced when the view says otherwise | Done another way |
| Selectors, cascade, specificity, `!important` | None. A look applies only where it is named | Left out |
| Inherited styles | None, but the ink that stands out from the fill behind | Left out |
| Refs to elements, measuring | None. A view cannot ask an element a question | Left out |
| Component classes, lifecycle methods | None | Left out |
| Animation callbacks, `onAnimationEnd` | None. State is at the end already; a wait is a job | Left out |
| A drawing engine, a shader compiler, codecs | None. A layer borrows them | Left out |

## Keywords

The 183 different keywords of Python 3.13, TypeScript 6 (which includes
JavaScript), Java 21, Rust 2024, Go and C11, counting words that are special
only in some places.

| Lidra | Their keywords |
|---|---|
| `fn` | `def` `function` `func` `fn` |
| `fn(x) { ... }` | `lambda` |
| `if`, `else` | `if` `else` `elif` |
| `match` | `match` `switch` `case` `default` `when` |
| `is` | `is` `typeof` `instanceof` |
| `_` | `_` |
| `for ... in` | `for` `in` `of` `range` |
| `while` | `while` `loop` `do` |
| `break`, `continue` | `break` `continue` |
| `return` | `return` |
| `fail`, `fails`, `try` | `raise` `throw` `throws` `try` `except` `catch` |
| `with` | `with` `using` `finally` `defer` |
| `bug` | `assert` `asserts` `_Static_assert` |
| `true`, `false` | `True` `False` `true` `false` |
| `and`, `or`, `not` | `and` `or` `not` |
| `None` | `None` `null` `undefined` |
| `const` | `const` `let` `final` `static` `'static` `readonly` `auto` |
| `var` | `var` `mut` |
| `=` on a field | `set` |
| `type`, records | `struct` `record` `type` `typedef` `object` |
| `type`, cases | `enum` `union` `sealed` `non-sealed` `permits` |
| Named types with rules | `unique` `symbol` |
| Basic types | `boolean` `byte` `char` `double` `float` `int` `long` `short` `number` `string` `bigint` `signed` `unsigned` `_Bool` |
| `Decimal` and `Float`; other number kinds are a library | `_Complex` `_Imaginary` |
| No result: leave out `-> Type` | `void` `never` `_Noreturn` |
| Generics | `infer` `keyof` `satisfies` `where` `_Generic` `out` `intrinsic` |
| `Map` | `map` |
| Record of functions, or cases | `interface` `trait` `impl` `implements` `abstract` `dyn` `virtual` `override` |
| Records, functions and one `app` | `class` `constructor` `new` `this` `self` `Self` `super` `extends` `get` `accessor` `del` `delete` |
| `module` | `module` `mod` `package` `namespace` `crate` |
| `import`, `export` | `import` `from` `as` `export` `exports` `use` `uses` `pub` `public` `private` `protected` `priv` `open` `opens` `provides` `requires` `require` `transitive` `to` `extern` `global` `nonlocal` |
| `import ... from c` | `native` `declare` `unsafe` `safe` |
| `together` | `go` `async` `await` |
| `Locked` | `synchronized` `_Atomic` |
| `Queue` | `chan` |
| Not needed: data never changes | `volatile` `restrict` |
| Names inside a task | `_Thread_local` |
| Worked out by the compiler | `move` `ref` `box` `unsized` `inline` `register` `sizeof` `_Alignas` `_Alignof` `raw` |
| Left out: a last call that uses no space | `become` |
| A list or a `Queue` | `yield` `gen` |
| `Json` | `any` `unknown` |
| `=> {}` | `pass` |
| Not needed | `debugger` `strictfp` `transient` |
| Left out: jumps | `goto` `fallthrough` |
| Left out: waiting on several queues | `select` |
| Left out: macros | `macro` `macro_rules` |
