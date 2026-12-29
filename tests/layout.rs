//! The one layout that `lidra check` puts every file in.

mod common;
use common::*;
use std::fs;

/// The file as `lidra check` leaves it. A second check must change nothing.
fn laid_out(code: &str) -> String {
    let folder = Folder::with("try.lid", code);
    let first = folder.lidra(&["check", "try.lid"]);
    let laid = fs::read_to_string(folder.0.join("try.lid")).unwrap();
    assert_eq!(first.out.contains("in Lidra's layout"), laid != code, "{}{}", first.out, first.err);
    let again = folder.lidra(&["check", "try.lid"]);
    assert_eq!(fs::read_to_string(folder.0.join("try.lid")).unwrap(), laid);
    assert!(!again.out.contains("in Lidra's layout"), "{}", again.out);
    laid
}

const START: &str = "goal Try \"Try something.\"\n\nmodule Try for Try\n\n";

/// Code after a goal and module becomes this.
#[track_caller]
fn becomes(code: &str, wanted: &str) {
    let laid = laid_out(&format!("{START}{code}"));
    assert_eq!(laid.strip_prefix(START), Some(wanted), "got:\n{laid}");
}

/// Code after a goal and module is already in the layout.
#[track_caller]
fn stays(code: &str) {
    becomes(code, code);
}

// @spec LANG-060, LANG-064
#[test]
fn check_writes_the_layout_and_says_so() {
    let folder = Folder::with("try.lid", "goal Try \"Try something.\"\nmodule Try for Try\n\nfn a()->Int{1}\n\n\ntest a()==1");
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    assert_eq!(ran.out, "Put try.lid in Lidra's layout: 3 lines changed.\nOK: 1 goal, 1 function, 1 test (1 run)\n");
    let laid = fs::read_to_string(folder.0.join("try.lid")).unwrap();
    assert_eq!(laid, format!("{START}fn a() -> Int {{ 1 }}\n\ntest a() == 1\n"));
    let written = fs::metadata(folder.0.join("try.lid")).unwrap().modified().unwrap();
    assert_eq!(folder.lidra(&["check", "try.lid"]).out, "OK: 1 goal, 1 function, 1 test (unchanged)\n");
    assert_eq!(fs::metadata(folder.0.join("try.lid")).unwrap().modified().unwrap(), written);
}

// @spec LANG-060
#[test]
fn problems_are_shown_at_their_new_lines() {
    let folder = Folder::with("try.lid", format!("{START}fn a() -> Int {{ const b = 1; }}").replace("; ", "\n b.c "));
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 1);
    assert!(ran.out.starts_with("Put try.lid in Lidra's layout: "), "{}", ran.out);
    assert!(ran.err.starts_with("try.lid:7:"), "{}", ran.err);
}

// @spec LANG-060
#[test]
fn a_file_that_cannot_be_read_is_left_alone() {
    let code = format!("{START}fn  a( {{ 1 }}\n");
    let folder = Folder::with("try.lid", &code);
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str()), (1, ""));
    assert_eq!(fs::read_to_string(folder.0.join("try.lid")).unwrap(), code);
}

// @spec LANG-060
#[test]
fn only_check_writes_and_it_writes_every_file_of_the_program() {
    let folder = Folder::with("try.lid", "goal Try \"Try something.\"\nmodule Try for Try\nimport one from Other\ntest one()==1\n");
    folder.write("other.lid", "goal Other \"Help.\"\nmodule Other for Other\nexport fn one()->Int{1}\n");
    let before = (fs::read_to_string(folder.0.join("try.lid")).unwrap(), fs::read_to_string(folder.0.join("other.lid")).unwrap());
    folder.lidra(&["test", "try.lid"]);
    folder.lidra(&["intent", "try.lid"]);
    assert_eq!((fs::read_to_string(folder.0.join("try.lid")).unwrap(), fs::read_to_string(folder.0.join("other.lid")).unwrap()), before);
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.err, "");
    assert_eq!(fs::read_to_string(folder.0.join("other.lid")).unwrap(), "goal Other \"Help.\"\n\nmodule Other for Other\n\nexport fn one() -> Int { 1 }\n");
    assert_eq!(fs::read_to_string(folder.0.join("try.lid")).unwrap(), "goal Try \"Try something.\"\n\nmodule Try for Try\n\nimport one from Other\n\ntest one() == 1\n");
}

// @spec LANG-061
#[test]
fn every_sample_program_is_in_the_layout() {
    let mut count = 0;
    for folder in ["docs/programs", "docs/programs/shop", "examples"] {
        for name in names(std::path::Path::new(folder)) {
            if !name.ends_with(".lid") {
                continue;
            }
            let code = fs::read_to_string(format!("{folder}/{name}")).unwrap();
            let copy = Folder::with(&name, &code);
            let ran = copy.lidra(&["check", &name]);
            let laid = fs::read_to_string(copy.0.join(&name)).unwrap();
            if laid != code {
                let pairs = code.lines().zip(laid.lines()).enumerate().find(|(_, (a, b))| a != b);
                panic!("{name} is not in the layout, from {pairs:?}\n{}", ran.out);
            }
            assert!(!ran.err.contains("expected"), "{name} cannot be read: {}", ran.err);
            count += 1;
        }
    }
    assert!(count > 15);
}

// @spec LANG-061, LANG-062
#[test]
fn a_call_that_is_too_long_is_split_at_every_comma() {
    becomes(
        "const a = some_function(first_value, second: another_value, third: yet_another_value, z: 1)\n",
        "const a = some_function(\n  first_value,\n  second: another_value,\n  third: yet_another_value,\n  z: 1,\n)\n",
    );
    becomes("const a = [\n  1,\n  2,\n]\n", "const a = [1, 2]\n");
    becomes("const a = [\"a\" : 1,\"b\":2 , ]\nconst b=[ : ]\n", "const a = [\"a\": 1, \"b\": 2]\nconst b = [:]\n");
    // Exactly 80 letters fit.
    stays("const a = [1111111111, 2222222222, 3333333333, 4444444444, 5555555555, 66666666]\n");
    becomes(
        "const a = [1111111111, 2222222222, 3333333333, 4444444444, 5555555555, 666666666]\n",
        "const a = [\n  1111111111,\n  2222222222,\n  3333333333,\n  4444444444,\n  5555555555,\n  666666666,\n]\n",
    );
}

// @spec LANG-061
#[test]
fn the_outermost_that_does_not_fit_is_split() {
    stays("const a = Order(\n  id: OrderId(\"A-100\"),\n  lines: [Line(item: Tea, price: 4.50, quantity: 2)],\n)\n");
    stays("test played(ticks: 9, held: right_held) == played(\n  ticks: 5,\n  held: right_held,\n  and_more: something_long,\n)\n");
}

// @spec LANG-061, LANG-062
#[test]
fn a_call_with_an_fn_and_more_is_split() {
    becomes(
        "const a = sorted(names, by: fn(name) { name.count })\n",
        "const a = sorted(\n  names,\n  by: fn(name) { name.count },\n)\n",
    );
    stays("const a = names.map(fn(name) { name.count })\n");
}

// @spec LANG-062
#[test]
fn a_lone_value_is_split_instead_of_what_holds_it() {
    becomes(
        "const a = Set([1111111111, 2222222222, 3333333333, 4444444444, 5555555555, 666666666])\n",
        "const a = Set([\n  1111111111,\n  2222222222,\n  3333333333,\n  4444444444,\n  5555555555,\n  666666666,\n])\n",
    );
    stays("const a = Courier(fn(receipt) {\n  const b = receipt\n  b\n})\n");
    stays("const a = shown(\n  \"A long text that has to stand on a line of its own, because it is too long\",\n)\n");
}

// @spec LANG-061
#[test]
fn parameters_are_split_as_values_are() {
    becomes(
        "fn long(first: List<Text>, second: Map<Text, Int>, third: Option<Decimal>) -> Int { 1 }\n",
        "fn long(\n  first: List<Text>,\n  second: Map<Text, Int>,\n  third: Option<Decimal>,\n) -> Int { 1 }\n",
    );
    becomes("fn a( n:Int=1 , go :fn( Int )->Text fails Bad,)->Int{n}\n", "fn a(n: Int = 1, go: fn(Int) -> Text fails Bad) -> Int { n }\n");
    becomes("fn a <T:Equal>(t:Map < T,Int >){}\n", "fn a<T: Equal>(t: Map<T, Int>) {}\n");
}

// @spec LANG-063
#[test]
fn blocks_open_when_they_hold_more_than_one_short_statement() {
    becomes("fn a() -> Int {\n  1\n}\n", "fn a() -> Int { 1 }\n");
    becomes("fn a() -> Int { const b = 1\n b }\n", "fn a() -> Int {\n  const b = 1\n  b\n}\n");
    becomes("fn a() { while true { break } }\n", "fn a() {\n  while true { break }\n}\n");
    becomes("fn a() { b = c.filter(fn(d) { d }) }\n", "fn a() {\n  b = c.filter(fn(d) { d })\n}\n");
    becomes(
        "fn a() -> Text { \"This text is long enough that it does not fit on the line above it\" }\n",
        "fn a() -> Text {\n  \"This text is long enough that it does not fit on the line above it\"\n}\n",
    );
}

// @spec LANG-063
#[test]
fn the_blocks_of_an_if_are_alike() {
    stays("fn a(n: Int) -> Int {\n  if n < 0 { 0 } else if n > 9 { 9 } else { n }\n}\n");
    becomes(
        "fn a(n: Int) -> Int {\n  if n < 0 { 0 } else { const b = n\n b }\n}\n",
        "fn a(n: Int) -> Int {\n  if n < 0 {\n    0\n  } else {\n    const b = n\n    b\n  }\n}\n",
    );
    stays("fn a(n: Int) -> Int {\n  if held.contains(ArrowLeft) and not held.contains(ArrowRight) {\n    -1\n  } else if n > 0 {\n    1\n  } else {\n    0\n  }\n}\n");
}

// @spec LANG-063
#[test]
fn each_branch_of_a_match_starts_a_line() {
    becomes(
        "fn a(n: Int) -> Int { match n { 0=>1\n 1 to 9 if n!=5=>{ 2 }\n -1 | 10  => 3\n _ => { const b = 1\n b } } }\n",
        "fn a(n: Int) -> Int {\n  match n {\n    0 => 1\n    1 to 9 if n != 5 => { 2 }\n    -1 | 10 => 3\n    _ => {\n      const b = 1\n      b\n    }\n  }\n}\n",
    );
    becomes(
        "fn a(n: Int) -> Int { match n { Some( Cup (size : Small,) )=>1\n [first,..rest,] => 2\n Bad|Worse  as why=>3\n \"a{ b }\"=>4 } }\n",
        "fn a(n: Int) -> Int {\n  match n {\n    Some(Cup(size: Small)) => 1\n    [first, ..rest] => 2\n    Bad | Worse as why => 3\n    \"a{ b }\" => 4\n  }\n}\n",
    );
}

// @spec LANG-065
#[test]
fn a_long_chain_starts_a_line_at_each_call() {
    becomes(
        "fn a() { counts.entries().sorted_by(largest, first: true).take(10).map(another_function).count }\n",
        "fn a() {\n  counts.entries()\n    .sorted_by(largest, first: true)\n    .take(10)\n    .map(another_function).count\n}\n",
    );
    stays("fn a() {\n  names.map(first)\n    .sorted_by(\n      fn(name) { name.count },\n      largest_first: true,\n    )\n    .take(10)\n}\n");
    stays("fn a() {\n  names.filter(first).map(fn(name) {\n    const b = name\n    b\n  })\n}\n");
    becomes("fn a() { b.c()\n  .d()\n  .e }\n", "fn a() { b.c().d().e }\n");
}

// @spec LANG-065
#[test]
fn long_sums_inside_parentheses_are_split_after_the_signs() {
    becomes(
        "fn a() -> Bool { (first_thing.is_ready() and second_thing.is_ready() and third * 2 == fourth_one) }\n",
        "fn a() -> Bool {\n  (\n    first_thing.is_ready() and\n    second_thing.is_ready() and\n    third * 2 == fourth_one\n  )\n}\n",
    );
    becomes("fn a() -> Int { (1+\n2)*- 3 }\n", "fn a() -> Int { (1 + 2) * -3 }\n");
    stays("fn a() -> Int { - -b }\n");
}

// @spec LANG-066
#[test]
fn fails_keeps_and_ends_have_their_places() {
    becomes("fn a()\n fails Bad\n{ 1 }\n", "fn a() fails Bad { 1 }\n");
    becomes(
        "fn a() fails Bad , Worse keeps one,Above.two { 1 }\n",
        "fn a() fails Bad, Worse\n  keeps one, Above.two\n{\n  1\n}\n",
    );
    becomes("recursive fn a() ends \"Soon.\" { 1 }\n", "recursive fn a()\n  ends \"Soon.\"\n{\n  1\n}\n");
    becomes(
        "fn once(saved: Todo, words: List<Text>, today: Date) -> Todo fails NotUnderstood { 1 }\n",
        "fn once(saved: Todo, words: List<Text>, today: Date) -> Todo\n  fails NotUnderstood\n{\n  1\n}\n",
    );
}

// @spec LANG-067
#[test]
fn blank_lines_set_long_declarations_apart() {
    becomes("const a = 1\nconst b = 2\n\n\n\nconst c = 3\n", "const a = 1\nconst b = 2\n\nconst c = 3\n");
    becomes("const a = 1\nfn b() {\n\n  c()\n\n\n  d()\n\n}\nconst e = 1\n", "const a = 1\n\nfn b() {\n  c()\n\n  d()\n}\n\nconst e = 1\n");
    becomes("fn b() {\n  c()\n  d()\n}\ntest b() == 1\ntest {\n  b()\n  c()\n}\n", "fn b() {\n  c()\n  d()\n}\ntest b() == 1\ntest {\n  b()\n  c()\n}\n");
    let laid = laid_out("goal A \"A.\"\n\n rule b \"B.\"\ngoal C in A \"C.\"\napp Try for A\nstate d :Int=0\nstate e:Text = \"\"\nimport x as y,z from M\nimport w from W\nconst f = 1\n");
    assert_eq!(laid, "goal A \"A.\"\n  rule b \"B.\"\n\ngoal C in A \"C.\"\n\napp Try for A\n  state d: Int = 0\n  state e: Text = \"\"\n\nimport x as y, z from M\nimport w from W\n\nconst f = 1\n");
}

// @spec LANG-061
#[test]
fn types_and_errors_have_one_form() {
    becomes("type P { a :Int, b: Text\n rule c \"C.\" { a > 0 } }\n", "type P {\n  a: Int\n  b: Text\n  rule c \"C.\" { a > 0 }\n}\n");
    becomes("type S = Small|Large( extra :Int )\n", "type S = Small | Large(extra: Int)\n");
    becomes("export type N:Text \"Why.\"\nrule c \"C.\" { value.count > 0 }\n", "export type N: Text \"Why.\"\n  rule c \"C.\" { value.count > 0 }\n");
    becomes(
        "type Sum = Number(value: Decimal) | Negative(of: Sum) | Both(left: Sum, sign: Sign, right: Sum)\n",
        "type Sum =\n  | Number(value: Decimal)\n  | Negative(of: Sum)\n  | Both(left: Sum, sign: Sign, right: Sum)\n",
    );
    stays("error Bad(reason: Text) \"A long text that stays on the line, since splitting would not help: {reason}\"\n");
    becomes("error Bad( n:Int )\"{n} is bad.\"\n", "error Bad(n: Int) \"{n} is bad.\"\n");
}

// @spec LANG-060, LANG-061
#[test]
fn a_text_of_many_lines_moves_with_its_code() {
    let folder = Folder::with("try.lid", format!("{START}fn a() -> Text {{\n        \"\"\"\n        one {{1}}\n\n          two\n    \"\"\"\n}}\ntest a() == \"one 1\\n\\n  two\"\n"));
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    let laid = fs::read_to_string(folder.0.join("try.lid")).unwrap();
    assert_eq!(laid, format!("{START}fn a() -> Text {{\n  \"\"\"\n  one {{1}}\n\n    two\n  \"\"\"\n}}\ntest a() == \"one 1\\n\\n  two\"\n"));
}

// @spec EXPR-063
#[test]
fn a_change_of_a_name_by_itself_is_written_short() {
    becomes(
        "fn a() {\n  n = n + 1\n  n = n - b * 2\n  n = n * (b + 1)\n  n = n / 2\n  c.d[1] = c.d[1] + 1\n}\n",
        "fn a() {\n  n += 1\n  n -= b * 2\n  n *= (b + 1)\n  n /= 2\n  c.d[1] += 1\n}\n",
    );
    // These are something else, or would be refused.
    stays("fn a() {\n  n = b + n\n  n = n - b - 1\n  n = n / b\n  n = n / 0\n  c[d()] = c[d()] + 1\n}\n");
}

// @spec EXPR-077
#[test]
fn a_value_named_as_it_is_spelled_is_written_once() {
    becomes("const a = Line(item: Tea, price: price, quantity: order.quantity)\n", "const a = Line(item: Tea, price, quantity: order.quantity)\n");
}

// @spec LANG-061, LANG-063
#[test]
fn tests_views_and_lines_of_every_kind_have_one_form() {
    becomes(
        "test Above.b:a() fails Bad( 1 )\ntest b{ a() }\ntest c: after [ a() ] d==1\ntest typing [\"a\"] shows [\"b\"]\ntest for any n:Int,m in 1 to 3{ n==m }\n",
        "test Above.b: a() fails Bad(1)\ntest b { a() }\ntest c: after [a()] d == 1\ntest typing [\"a\"] shows [\"b\"]\ntest for any n: Int, m in 1 to 3 { n == m }\n",
    );
    becomes(
        "view A(b: Int) { state c:Int=0\n action d() { c = 1 }\n Page(title: \"a\") keyed b { Words(\"{c}\") } }\n",
        "view A(b: Int) {\n  state c: Int = 0\n  action d() { c = 1 }\n  Page(title: \"a\") keyed b {\n    Words(\"{c}\")\n  }\n}\n",
    );
    becomes(
        "fn a() {\n  for b , c  in try d keyed e { b }\n  const f:Int=try g() else bug \"No.\"\n  var h = not i is Some( j )\n  with k=l(),m = n() { k }\n  together { o() }\n  return\n}\n",
        "fn a() {\n  for b, c in try d keyed e { b }\n  const f: Int = try g() else bug \"No.\"\n  var h = not i is Some(j)\n  with k = l(), m = n() { k }\n  together { o() }\n  return\n}\n",
    );
}
