//! Doing things at once: docs/intent/together.

mod common;
use common::*;
use std::time::{Duration, Instant};

/// Runs a program, and gives how long it took once built.
fn run(code: &str) -> (Ran, Duration) {
    let folder = Folder::with("try.lid", format!("{TOP}{code}"));
    let built = folder.lidra(&["build", "try.lid"]);
    assert_eq!((built.code, built.err.as_str()), (0, ""), "{code}");
    let start = Instant::now();
    (ran(std::process::Command::new(folder.0.join("try")).current_dir(&folder.0)), start.elapsed())
}

fn prints(code: &str, out: &str) {
    let (ran, _) = run(code);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, out, ""), "{code}");
}

const ODD: &str = "error Odd(n: Int) \"{n} is odd.\"\nfn even(n: Int) -> Int fails Odd {\n  if n.bit_and(1) == 1 { fail Odd(n) }\n  n\n}\n";

/// Work that takes a while without waiting for anything.
const SLOW: &str = "fn slow(turns: Int) -> Int {\n  var n = 1\n  for at in 1 to turns { n = (n * 31 + at).bit_and(65535) }\n  n\n}\n";

// Tasks

// @spec TOG-001, TOG-002, TOG-014
#[test]
fn a_together_gives_each_line_its_value() {
    holds(
        "fn a(n: Int) -> Text {\n  together {\n    const twice = n * 2\n    const text = \"<{n}>\"\n    const list = [n, n]\n  }\n  \"{twice} {text} {list.count}\"\n}",
        &["a(3) == \"6 <3> 2\""],
    );
    prints("fn a(n: Int) -> Text {\n  together {\n    const twice = n * 2\n    const text = \"<{n}>\"\n  }\n  \"{twice} {text}\"\n}\nfn main(t: system.Terminal) { t.print(a(3)) }\n", "6 <3>\n");
}

// @spec TOG-001, TOG-050
#[test]
fn tasks_that_wait_do_not_hold_up_each_other() {
    let (ran, took) = run("fn nap(clock: system.Clock, n: Int) -> Int {\n  clock.wait(300.milliseconds)\n  n\n}\nfn main(t: system.Terminal, clock: system.Clock) {\n  together {\n    const a = nap(clock, n: 1)\n    const b = nap(clock, n: 2)\n    const c = nap(clock, n: 3)\n  }\n  t.print(\"{a + b + c}\")\n}\n");
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("6\n", ""));
    assert!(took >= Duration::from_millis(300) && took < Duration::from_millis(700), "{took:?}");
}

// @spec TOG-003
#[test]
fn each_line_is_a_const_or_a_call_that_gives_nothing() {
    let of = |line: &str| problems(&format!("fn b() -> Int {{ 1 }}\nfn a(t: system.Terminal) {{\n  together {{\n    t.print(\"a\")\n    {line}\n  }}\n}}"));
    let wanted = "7: each line of a together is a const, or a call that gives nothing";
    has(&of("var n = 1"), wanted);
    has(&of("if true { t.print(\"b\") }"), wanted);
    has(&of("for n in 1 to 2 { t.print(\"{n}\") }"), wanted);
    has(&of("b()"), "7: this gives an Int that nothing uses");
    has(&problems("fn a() {\n  together {}\n}"), "4: this together does nothing");
}

// @spec TOG-004
#[test]
fn a_line_cannot_use_what_another_makes() {
    let shown = problems("fn a() -> Int {\n  together {\n    const one = 1\n    const two = one + 1\n  }\n  two\n}");
    has(&shown, "6: one is made by another line of this together, so it may not be there yet. Put this line after the block");
    has(&problems("fn a() -> Int {\n  together {\n    const one = two\n    const two = 1\n  }\n  one + two\n}"), "5: two is made by another line of this together, so it may not be there yet. Put this line after the block");
}

// @spec TOG-005
#[test]
fn a_line_sees_a_var_as_it_was() {
    holds("fn a() -> Int {\n  var n = 1\n  n += 1\n  together {\n    const one = n * 10\n    const two = n * 100\n  }\n  n += 1\n  one + two + n\n}", &["a() == 223"]);
    has(
        &problems("fn a() -> Int {\n  var n = 1\n  together {\n    const one = if n == 1 {\n      n = 2\n      3\n    } else { 4 }\n  }\n  n = 3\n  one + n\n}"),
        "7: n is outside this together, and its lines cannot change it",
    );
}

// @spec TOG-006
#[test]
fn nothing_but_an_error_leaves_a_together_early() {
    let of = |leave: &str| problems(&format!("fn a() -> Int {{\n  for n in 1 to 3 {{\n    together {{\n      const one = if n == 1 {{ {leave} }} else {{ 4 }}\n    }}\n    if one == 4 {{ return n }}\n  }}\n  0\n}}"));
    has(&of("return 1"), "6: return cannot leave a together. A line gives its value, or an error");
    has(&of("break"), "6: break cannot leave a together. A line gives its value, or an error");
    has(&of("continue"), "6: continue cannot leave a together. A line gives its value, or an error");
}

// @spec TOG-007, TOG-008
#[test]
fn maps_together_in_the_order_of_the_list() {
    holds(
        &format!("{ODD}fn all(list: List<Int>) -> List<Int> fails Odd {{ try list.map_together(even) }}"),
        &["[3, 1, 2].map_together(fn(n) { n * 2 }) == [6, 2, 4]", "all([2, 4]) == [2, 4]", "all([]) == []", "all([2, 3, 4, 5]) fails Odd(3)", "[\"a\", \"b\"].map_together(fn(x) { \"{x}{x}\" }, limit: 1) == [\"aa\", \"bb\"]"],
    );
    prints(
        &format!("{SLOW}fn numbers() -> List<Int> {{\n  var list: List<Int> = []\n  for n in 1 to 200 {{ list = list.add(n) }}\n  list\n}}\nfn main(t: system.Terminal) {{\n  const made = numbers().map_together(fn(n) {{ slow(n * 10) }}, limit: 7)\n  const same = made == numbers().map(fn(n) {{ slow(n * 10) }})\n  t.print(if same {{ \"same\" }} else {{ \"not\" }})\n}}\n"),
        "same\n",
    );
}

// @spec TOG-008
#[test]
fn runs_no_more_at_once_than_the_limit() {
    let of = |limit: &str| run(&format!("fn main(clock: system.Clock) {{\n  [1, 2, 3, 4].each_together(fn(_) {{ clock.wait(200.milliseconds) }}{limit})\n}}\n")).1.as_millis();
    let (two, four) = (of(", limit: 2"), of(", limit: 4"));
    assert!((400..700).contains(&two) && (200..390).contains(&four), "{two} {four}");
}

// When one fails

// @spec TOG-010, TOG-020
#[test]
fn an_error_stops_the_tasks_after_it() {
    // The second line would never end.
    let (ran, took) = run(&format!("{ODD}fn spin() -> Int {{\n  var n = 0\n  while n >= 0 {{ n = (n + 1).bit_and(1023) }}\n  n\n}}\nfn run(t: system.Terminal) fails Odd {{\n  together {{\n    const a = try even(3)\n    const b = spin()\n  }}\n  t.print(\"{{a + b}}\")\n}}\n\nfn main(t: system.Terminal) exits 1 {{\n  match run(t) {{\n    Odd as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n"));
    assert_eq!((ran.code, ran.err.as_str()), (1, "3 is odd.\n"));
    assert!(took < Duration::from_secs(5));
}

// @spec TOG-011, TOG-012
#[test]
fn tasks_before_an_error_go_on_until_they_wait() {
    let of = |first: &str| {
        run(&format!("{ODD}{SLOW}fn computes() -> Int fails Odd {{ try even(slow(30_000_000) * 2 + 1) }}\nfn waits(clock: system.Clock) -> Int {{\n  clock.wait(30.seconds)\n  2\n}}\nfn run(t: system.Terminal, clock: system.Clock) fails Odd {{\n  together {{\n    const a = {first}\n    const b = try even(3)\n  }}\n  const n = waits(clock) + (try computes())\n  t.print(\"{{a + b + n}}\")\n}}\n\nfn main(t: system.Terminal, clock: system.Clock) exits 1 {{\n  match run(t, clock) {{\n    Odd as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n"))
    };
    // It would have been the first error in order, so it is the one given.
    let (ran, _) = of("try computes()");
    assert!(ran.err.ends_with(" is odd.\n") && ran.err != "3 is odd.\n", "{}", ran.err);
    let (ran, took) = of("waits(clock)");
    assert_eq!(ran.err, "3 is odd.\n");
    assert!(took < Duration::from_secs(10), "{took:?}");
}

// @spec TOG-012, TOG-013
#[test]
fn a_bug_counts_only_if_its_task_comes_first() {
    let of = |first: &str, second: &str| run(&format!("{ODD}fn broken(n: Int) -> Int {{\n  if n > 0 {{ bug \"On purpose.\" }}\n  n\n}}\nfn run(t: system.Terminal) fails Odd {{\n  together {{\n    const a = {first}\n    const b = {second}\n  }}\n  t.print(\"{{a + b}}\")\n}}\n\nfn main(t: system.Terminal) exits 1 {{\n  match run(t) {{\n    Odd as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n")).0;
    assert_eq!(of("try even(3)", "broken(1)").err, "3 is odd.\n");
    let shown = of("broken(1)", "try even(3)");
    assert_eq!((shown.code, shown.err.as_str()), (101, "try.lid:9:14: On purpose.\n  module Try: Try something.\n"));
}

// @spec TOG-013, ERR-022
#[test]
fn a_bug_in_a_task_of_an_action_abandons_the_action() {
    let code = "app Try \"Try something.\"\n  state n: Int = 0\n\naction step(by: Int) {\n  together {\n    const a = half(by)\n    const b = by * 2\n  }\n  n += a + b\n}\nfn half(by: Int) -> Int {\n  if by == 3 { bug \"Not three.\" }\n  by\n}\nfn main(t: system.Terminal) {\n  t.run(read: fn(line) { step(if line == \"three\" { 3 } else { 1 }) }, show: fn(it) { \"{it.n}\" })\n}\n";
    let ran = Folder::with("try.lid", code).typed("one\nthree\none\n");
    assert_eq!(ran.out, "3\n6\n");
    assert!(ran.err.contains("Not three."), "{}", ran.err);
}

// Stopping

// @spec TOG-021, TOG-026, FLOW-051
#[test]
fn a_stopped_task_closes_what_it_opened() {
    let code = format!("{ODD}fn writes(files: system.Files, clock: system.Clock, name: Text) -> Int fails FileError {{\n  try with file = files.create(name) {{\n    try file.write(\"kept\")\n    clock.wait(30.seconds)\n  }}\n  1\n}}\nfn both(files: system.Files, clock: system.Clock) -> Int fails FileError {{\n  together {{\n    const a = try writes(files, clock, name: \"a\")\n    const b = try writes(files, clock, name: \"b\")\n  }}\n  a + b\n}}\nfn fails_late(clock: system.Clock) -> Int fails Odd {{\n  clock.wait(200.milliseconds)\n  try even(3)\n}}\nfn run(t: system.Terminal, files: system.Files, clock: system.Clock) fails Odd, FileError {{\n  together {{\n    const all = try both(files, clock)\n    const late = try fails_late(clock)\n  }}\n  t.print(\"{{all + late}}\")\n}}\n\nfn main(t: system.Terminal, files: system.Files, clock: system.Clock) exits 1 {{\n  match run(t, files, clock) {{\n    Odd | FileError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n");
    let folder = Folder::with("try.lid", format!("{TOP}{code}"));
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!(ran.err, "3 is odd.\n");
    for name in ["a", "b"] {
        assert_eq!(std::fs::read_to_string(folder.0.join(name)).unwrap(), "kept");
    }
}

// @spec TOG-024, TOG-025
#[test]
fn a_time_limit_stops_what_takes_longer() {
    holds(
        &format!("{ODD}fn nap(clock: system.Clock, time: Duration, n: Int) -> Int fails TooSlow, Odd {{\n  const work = fn() {{\n    clock.wait(time)\n    try even(n)\n  }}\n  try clock.within(limit: 5.seconds, do: work)\n}}"),
        &[
            "nap(clock: system.Clock.mock(), time: 4.seconds, n: 2) == 2",
            "nap(clock: system.Clock.mock(), time: 4.seconds, n: 3) fails Odd(3)",
            "nap(clock: system.Clock.mock(), time: 6.seconds, n: 2) fails TooSlow",
        ],
    );
    let (ran, took) = run("fn spin() -> Int {\n  var n = 0\n  while n >= 0 { n = (n + 1).bit_and(1023) }\n  n\n}\nfn main(t: system.Terminal, clock: system.Clock) {\n  const text = match clock.within(limit: 200.milliseconds, do: fn() { spin() }) {\n    n => \"{n}\"\n    TooSlow => \"too slow\"\n  }\n  const well = match clock.within(limit: 20.seconds, do: fn() { 7 }) {\n    n => \"{n}\"\n    TooSlow => \"too slow\"\n  }\n  t.print(\"{text} {well}\")\n}\n");
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("too slow 7\n", ""));
    assert!(took >= Duration::from_millis(200) && took < Duration::from_secs(5), "{took:?}");
}

// Queues

const FEED: &str = "fn feed(queue: Queue<Int>, count: Int) {\n  for n in 1 to count { queue.put(n) }\n  queue.finish()\n}\nfn total(queue: Queue<Int>) -> Text {\n  var all = \"\"\n  for n in queue { all = \"{all}{n},\" }\n  all\n}\nfn through(count: Int, limit: Int) -> Text {\n  const queue: Queue<Int> = Queue(limit)\n  together {\n    feed(queue, count)\n    const all = total(queue)\n  }\n  all\n}\n";

// @spec TOG-030, TOG-031, TOG-034
#[test]
fn a_queue_hands_items_over_in_order() {
    holds(FEED, &["through(count: 5, limit: 2) == \"1,2,3,4,5,\"", "through(count: 0, limit: 1) == \"\""]);
    passes("test {\n  const queue: Queue<Int> = Queue(5)\n  queue.put(1)\n  queue.put(2)\n  queue.waiting == 2\n}\n");
    prints(&format!("{FEED}fn main(t: system.Terminal) {{\n  const few = through(count: 5, limit: 1)\n  const same = if through(count: 3000, limit: 3) == through(count: 3000, limit: 5000) {{ \"same\" }} else {{ \"not\" }}\n  t.print(\"{{few}} {{same}}\")\n}}\n"), "1,2,3,4,5, same\n");
}

// @spec TOG-032
#[test]
fn putting_after_finish_is_a_bug() {
    let (ran, _) = run("fn main() {\n  const queue: Queue<Int> = Queue(5)\n  queue.finish()\n  queue.put(1)\n}\n");
    assert_eq!((ran.code, ran.err.as_str()), (101, "try.lid:6:3: queue.put(1) comes after this queue was finished\n  module Try: Try something.\n"));
}

// @spec TOG-033
#[test]
fn says_when_every_task_waits_on_a_queue() {
    let (ran, _) = run("fn take(queue: Queue<Int>) -> Int {\n  var all = 0\n  for n in queue { all += n }\n  all\n}\nfn give(queue: Queue<Int>, other: Queue<Int>) {\n  queue.put(1)\n  for n in other { queue.put(n) }\n}\nfn main(t: system.Terminal) {\n  const queue: Queue<Int> = Queue(5)\n  const other: Queue<Int> = Queue(5)\n  together {\n    give(queue, other)\n    const all = take(queue)\n  }\n  t.print(\"{all}\")\n}\n");
    assert_eq!(ran.code, 101);
    assert_eq!(ran.err, "try.lid:10:12: every task is waiting on a queue, so none can go on\n  waiting at try.lid:10:12: other\n  waiting at try.lid:5:12: queue\n  module Try: Try something.\n");
    // A task that ends may leave the others with nothing to wait for.
    let (ran, _) = run("fn take(queue: Queue<Int>) -> Int {\n  var all = 0\n  for n in queue { all += n }\n  all\n}\nfn main(t: system.Terminal) {\n  const queue: Queue<Int> = Queue(5)\n  together {\n    queue.put(1)\n    const all = take(queue)\n  }\n  t.print(\"{all}\")\n}\n");
    assert!(ran.err.starts_with("try.lid:5:12: every task is waiting on a queue"), "{}", ran.err);
}

// Locked values

// @spec TOG-035
#[test]
fn a_shared_value_says_why() {
    has(&problems("fn a() -> Int {\n  const n = Locked(start: 1)\n  n.value\n}"), "4: Locked needs a value for why");
    has(&problems("fn a() -> Int {\n  const n = Locked(start: 1, why: \"\")\n  n.value\n}"), "4: this Locked does not say why its data must be shared");
    has(&problems("fn a(why: Text) -> Int {\n  const n = Locked(start: 1, why)\n  n.value\n}"), "4: a Locked says why in quotes, so that lidra intent can list it");
    let folder = Folder::with("try.lid", format!("{TOP}fn a() -> Int {{\n  const n = Locked(start: 1, why: \"Every task counts.\")\n  n.value\n}}\ntest a() == 1\n"));
    let shown = folder.lidra(&["intent", "try.lid"]);
    assert!(shown.out.contains("shared on line 4: Every task counts."), "{}{}", shown.out, shown.err);
}

// @spec TOG-036, TOG-037, TOG-044
#[test]
fn applies_every_change_once() {
    prints(
        "fn count(seen: Locked<List<Int>>, all: Locked<Int>, names: Locked<Map<Text, Int>>, whole: Locked<Text>) {\n  for n in 1 to 20_000 {\n    seen.change_at(place: n.bit_and(3), by: fn(it) { it + 1 })\n    all.change(fn(it) { it + 1 })\n    names.change_at(place: \"b\", by: fn(it) { it + 1 })\n    if n < 50 { whole.change(fn(it) { \"{it}.\" }) }\n  }\n}\nfn main(t: system.Terminal) {\n  const seen = Locked(start: [0, 0, 0, 0], why: \"A test.\")\n  const all = Locked(start: 0, why: \"A test.\")\n  const names = Locked(start: [\"a\": 1, \"b\": 0], why: \"A test.\")\n  const whole = Locked(start: \"\", why: \"A test.\")\n  [1, 2, 3, 4].each_together(fn(_) { count(seen, all, names, whole) }, limit: 4)\n  const b = names.value[\"b\"] else 0\n  t.print(\"{seen.value[0] else 0} {seen.value[3] else 0} {all.value} {b} {whole.value.bytes.count}\")\n}\n",
        "20000 20000 80000 80000 196\n",
    );
    let (ran, _) = run("fn main() {\n  const seen = Locked(start: [1], why: \"A test.\")\n  seen.change_at(place: 4, by: fn(it) { it + 1 })\n}\n");
    assert!(ran.err.starts_with("try.lid:5:3: seen.change_at(place: 4, by: fn(it) { it + 1 }) has nothing to change, because the list has 1 item\n"), "{}", ran.err);
}

// @spec TOG-038
#[test]
fn a_change_only_computes() {
    let of = |by: &str| problems(&format!("fn a(t: system.Terminal, queue: Queue<Int>, other: Locked<Int>, how: fn(Int) -> Int) {{\n  const n = Locked(start: 1, why: \"A test.\")\n  n.change({by})\n  t.print(\"{{n.value + other.value + queue.waiting + how(1)}}\")\n}}"));
    has(&of("fn(it) {\n    t.print(\"a\")\n    it\n  }"), "5: a change only computes, and this one uses t, a system.Terminal");
    has(&of("fn(it) { it + queue.waiting }"), "5: a change only computes, and this one uses queue, a Queue<Int>");
    has(&of("fn(it) { it + other.value }"), "5: a change only computes, and this one uses other, a Locked<Int>");
    has(&of("fn(it) { how(it) }"), "5: a change only computes, and this one uses how, a function");
    has(&of("how"), "5: write the function of a change here, or give one by its name, so that what it uses can be seen");
    has(&of("fn(it) { try 1.quotient(it) }"), "5: change takes a function that cannot fail, but this one can fail with DivideByZero");
}

// @spec TOG-039
#[test]
fn a_change_is_finished_before_its_task_stops() {
    prints(
        &format!("{SLOW}fn main(t: system.Terminal, clock: system.Clock) {{\n  const n = Locked(start: 0, why: \"A test.\")\n  const work = fn() {{ n.change(fn(it) {{ it + slow(100_000_000) }}) }}\n  match clock.within(limit: 20.milliseconds, do: work) {{\n    TooSlow => t.print(\"too slow\")\n  }}\n  t.print(if n.value == slow(100_000_000) {{ \"whole\" }} else {{ \"cut\" }})\n}}\n"),
        "too slow\nwhole\n",
    );
}

// @spec TOG-043
#[test]
fn changes_each_item_where_it_is() {
    holds(&format!("{ODD}fn all(list: List<Int>) -> List<Int> fails Odd {{ try list.change_each_together(even) }}"), &["[1, 2, 3].change_each_together(fn(n) { n + 1 }) == [2, 3, 4]", "all([2, 3, 4, 5]) fails Odd(3)", "[\"a\", \"b\"].change_each_together(fn(x) { \"{x}!\" }) == [\"a!\", \"b!\"]"]);
    passes("test {\n  const before = [\"a\", \"b\"]\n  const after = before.change_each_together(fn(x) { \"{x}!\" })\n  before == [\"a\", \"b\"] and after == [\"a!\", \"b!\"]\n}\n");
}

// Tests and apps

// @spec TOG-040
#[test]
fn a_test_runs_one_task_at_a_time_in_order() {
    // One that fails at once shows the order that comes first.
    let ran = Folder::with("try.lid", format!("{TOP}{}", "fn a(t: system.Terminal, queue: Queue<Int>) {\n  t.print(\"a1\")\n  for n in queue { t.print(\"a{n}\") }\n  t.print(\"a3\")\n}\nfn b(t: system.Terminal, queue: Queue<Int>) {\n  t.print(\"b1\")\n  queue.put(2)\n  t.print(\"b2\")\n  queue.finish()\n  t.print(\"b3\")\n}\ntest {\n  const t = system.Terminal.mock()\n  const queue: Queue<Int> = Queue(5)\n  together {\n    a(t, queue)\n    b(t, queue)\n    t.print(\"c\")\n  }\n  t.printed() == []\n}\n")).lidra(&["check", "try.lid"]);
    assert!(ran.err.contains("t.printed() gave [\"a1\", \"b1\", \"b2\", \"b3\", \"a2\", \"a3\", \"c\"]"), "{}", ran.err);
    assert!(ran.err.contains("test failed\n"), "{}", ran.err);
}

// @spec TOG-041
#[test]
fn mock_time_moves_only_when_every_task_waits() {
    passes("fn nap(t: system.Terminal, clock: system.Clock, name: Text, time: Duration) {\n  clock.wait(time)\n  t.print(name)\n  clock.wait(time)\n  t.print(name)\n}\ntest {\n  const t = system.Terminal.mock()\n  const clock = system.Clock.mock()\n  together {\n    nap(t, clock, name: \"slow\", time: 5.minutes)\n    nap(t, clock, name: \"quick\", time: 2.minutes)\n    t.print(\"now\")\n  }\n  t.printed() == [\"now\", \"quick\", \"quick\", \"slow\", \"slow\"]\n}\n");
}

// @spec TOG-042
#[test]
fn an_app_runs_its_actions_in_order() {
    let code = "app Try \"Try something.\"\n  state seen: Text = \"\"\n\naction add(x: Text) { seen = \"{seen}{x}\" }\nfn main(t: system.Terminal) { t.run(read: fn(line) { add(line) }, show: fn(it) { it.seen }) }\n";
    assert_eq!(Folder::with("try.lid", code).typed("a\nb\nc\n").out, "a\nab\nabc\n");
}

// Memory

// @spec MEM-032
#[test]
fn each_task_has_its_own_depth() {
    let code = "recursive fn down(n: Int) -> Int\n  ends \"At 0.\"\n{\n  if n == 0 { 0 } else { 1 + down(n - 1) }\n}\nfn main(t: system.Terminal) {\n  together {\n    const a = down(9000)\n    const b = down(9000)\n    const c = down(9000)\n  }\n  t.print(\"{a + b + c}\")\n}\n";
    prints(code, "27000\n");
    let (ran, _) = run(&code.replace("c = down(9000)", "c = down(11000)"));
    assert!(ran.err.contains("calls itself more than 10,000 calls deep"), "{}", ran.err);
}

// @spec MEM-020
#[test]
fn values_pass_between_tasks_and_back() {
    prints(
        "type Tree = Leaf | Node(left: Tree, name: Text, right: Tree)\nrecursive fn grown(deep: Int, name: Text) -> Tree\n  ends \"At depth 0.\"\n{\n  if deep == 0 { Leaf } else { Node(left: grown(deep: deep - 1, name: \"{name}l\"), name, right: grown(deep: deep - 1, name: \"{name}r\")) }\n}\nrecursive fn size(tree: Tree) -> Int\n  ends \"At a Leaf.\"\n{\n  match tree {\n    Leaf => 0\n    Node(left, name, right) => size(left) + size(right) + name.bytes.count\n  }\n}\nfn main(t: system.Terminal) {\n  const tree = grown(deep: 8, name: \"t\")\n  var total = 0\n  for _ in 1 to 20 {\n    const sizes = [tree, tree, tree, tree].map_together(fn(it) { size(it) + size(tree) }, limit: 4)\n    const trees = [6, 7].map_together(fn(deep) { grown(deep, name: \"x\") })\n    for n in sizes { total += n }\n    for it in trees { total += size(it) }\n  }\n  t.print(\"{total}\")\n}\n",
        "308680\n",
    );
}

// What a program prints is only words, whatever Lidra's own C is called.
// @spec TOG-046
#[test]
fn words_in_a_text_are_never_code() {
    prints("fn main(t: system.Terminal) {\n  t.print(\"run_block hold_on stop_task wait_on /* hold_on */ // map_together_Int\")\n}\n", "run_block hold_on stop_task wait_on /* hold_on */ // map_together_Int\n");
}

// @spec TOG-045
#[test]
fn tasks_print_whole_lines_and_share_files() {
    let words = "x".repeat(200);
    let (ran, _) = run(&format!("fn main(t: system.Terminal) {{\n  (numbers()).each_together(fn(_) {{ t.print(\"{words}\") }})\n}}\nfn numbers() -> List<Int> {{\n  var list: List<Int> = []\n  for n in 1 to 500 {{ list = list.add(n) }}\n  list\n}}\n"));
    assert_eq!((ran.code, ran.out.lines().count()), (0, 500));
    assert!(ran.out.lines().all(|line| line == words));
    passes("fn save(files: system.Files, names: List<Text>) fails FileError {\n  try names.each_together(fn(name) { try files.write_text(name, text: \"<{name}>\") })\n}\ntest {\n  const files = system.Files.mock([:])\n  save(files, names: [\"a\", \"b\", \"c\"])\n  files.read_text(\"b\") == \"<b>\" and files.read_text(\"c\") == \"<c>\"\n}\n");
}
