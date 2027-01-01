//! Mock services, mock libraries and swapped functions: docs/intent/testing.

mod common;
use common::*;

/// The tea program, with changes to its files.
fn tea(changes: &[(&str, &str, &str)]) -> Folder {
    let folder = Folder::with("payments.lid", include_str!("../docs/programs/tea/payments.lid"));
    folder.write("payments.tests.lid", include_str!("../docs/programs/tea/payments.tests.lid"));
    folder.write("shop.lid", include_str!("../docs/programs/tea/shop.lid"));
    folder.write("shop.tests.lid", include_str!("../docs/programs/tea/shop.tests.lid"));
    for (file, from, to) in changes {
        let text = std::fs::read_to_string(folder.0.join(file)).expect("a file of the program");
        assert!(text.contains(from), "{from:?} is not in {file}");
        folder.write(file, text.replace(from, to));
    }
    folder
}

fn shop_passes(changes: &[(&str, &str, &str)]) {
    let ran = tea(changes).lidra(&["check", "shop.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{}", ran.out);
}

fn shop_fails(changes: &[(&str, &str, &str)], wanted: &[&str]) {
    let ran = tea(changes).lidra(&["check", "shop.lid"]);
    assert_ne!(ran.code, 0, "{}", ran.out);
    for wanted in wanted {
        assert!(ran.err.contains(wanted), "wanted {wanted:?} in:\n{}", ran.err);
    }
}

/// Everything in the tests of the shop after its import.
fn tests(body: &str) -> (&'static str, &'static str, String) {
    let whole = include_str!("../docs/programs/tea/shop.tests.lid");
    let from = whole.find("test paid_once").expect("its test");
    if body.contains("Bank()") {
        return ("shop.tests.lid", &whole[from..], body.to_string());
    }
    ("shop.tests.lid", whole, format!("tests for Shop\n\n{body}"))
}

fn with(body: &str) -> String {
    let ran = {
        let (file, from, to) = tests(body);
        tea(&[(file, from, &to)]).lidra(&["check", "shop.lid"])
    };
    format!("{}{}", ran.err, if ran.code == 0 { "" } else { "failed" })
}

fn has(body: &str, wanted: &[&str]) {
    let said = with(body);
    for wanted in wanted {
        assert!(said.contains(wanted), "wanted {wanted:?} in:\n{said}");
    }
}

// @spec TEST-005, TEST-030, TEST-031, TEST-034, TEST-035
#[test]
fn a_shop_is_tested_with_a_mock_bank_in_every_trouble() {
    shop_passes(&[]);
}

const NEW_NUMBER: [(&str, &str, &str); 1] = [("shop.lid", "Pay(payment) => finished(pay(net, clock, bank, payment))", "Pay(payment) => finished(pay(net, clock, bank, payment: payment.copy(order: OrderId(\"A-{clock.now().value}\"))))")];

// @spec TEST-015, TEST-034, TEST-035
#[test]
fn a_shop_that_forgets_its_order_pays_twice() {
    shop_fails(
        &NEW_NUMBER,
        &[
            "with trouble = Slow(30)",
            "ok        the bank has a bad day, and Ann presses Pay",
            "failed    the bank is well again, and Ann presses Pay if it is there",
            "bank.paid.count == 1",
            "bank.paid.count gave 2\n    expected 1",
            "the screen showed: Tea, 4.50 | Thank you!",
            "Bank was asked:\n      POST /payments  {\"order\":\"A-946728000\",\"amount\":4.5}  200, after 30 seconds",
            "rule paid_once: However often Pay is pressed, the bank takes the money once.",
        ],
    );
}

fn day(trouble: &str, holds: &str) -> String {
    format!(
        "test never_guesses {{
  const bank = Bank()
  const shop = main.start(net: system.Network.mock(services: [bank]))
  bank.becomes({trouble})
  shop.do(Press(\"Pay\"))
  {holds}
}}
"
    )
}

// @spec TEST-034
#[test]
fn each_trouble_is_as_the_table_says() {
    const WELL: &str = "shop.shows(\"Thank you!\")\n  bank.paid.count == 1";
    const LOST: &str = "shop.shows(\"The bank did not answer.\")\n  bank.paid.count == ";
    for (trouble, holds) in [
        ("Fine", WELL.to_string()),
        ("Slow(by: 9.seconds)", WELL.to_string()),
        ("Slow(by: 11.seconds)", format!("{LOST}1")),
        ("Broken", format!("{LOST}0")),
        ("Down", format!("{LOST}0")),
        ("Silent", format!("{LOST}0")),
        ("AnswerLost", format!("{LOST}1")),
    ] {
        assert_eq!(with(&day(trouble, &holds)), "", "{trouble}");
    }
    has(&day("AnswerLost", "bank.paid.count == 7"), &["Bank was asked:\n    POST /payments", "took it, answer lost"]);
}

// @spec TEST-031
#[test]
fn each_mock_starts_afresh() {
    assert_eq!(
        with(
            "test never_guesses {
  const one = Bank()
  const other = Bank()
  const net = system.Network.mock(services: [one])
  const answer = net.ask(Request.to(\"https://bank.example.com/payments\", method: \"POST\", body: Json.write(tea).bytes))
  answer.status == 200
  one.paid == [tea]
  other.paid == []
}
"
        ),
        ""
    );
}

// @spec TEST-030
#[test]
fn a_service_answers_only_under_its_address() {
    has(
        "test never_guesses {
  const net = system.Network.mock(services: [Bank()])
  net.get(\"https://bank.example.com.evil.com/payments\") == \"paid\"
}
",
        &["nothing answers there"],
    );
}

// @spec TEST-032
#[test]
fn a_test_cannot_set_a_mocks_state() {
    has(
        "test never_guesses {
  const bank = Bank()
  bank.paid = [tea]
  bank.paid.count == 1
}
",
        &["only an action of Bank changes paid"],
    );
    has("test never_guesses: Bank().owed == 1\n", &["Bank has no state called owed"]);
}

// @spec TEST-033
#[test]
fn an_error_in_a_mock_fails_the_test() {
    has(
        "test never_guesses {
  const net = system.Network.mock(services: [Bank()])
  net.get(\"https://bank.example.com/payments\") == \"paid\"
}
",
        &["Json.read(request.body.to_text())", "BadJson", "Bank was asked:\n    GET /payments", "failed"],
    );
}

// @spec TEST-004
#[test]
fn mocks_and_swaps_stand_in_a_tests_file() {
    let ran = tea(&[("payments.lid", "const patience", "mock Bank at \"https://bank.example.com\" {\n  action answer(request: Request) -> Answer { Answer.text(request.address) }\n}\n\nconst patience")]).lidra(&["check", "shop.lid"]);
    assert!(ran.err.contains("a mock stands only in a tests file, which is shop.tests.lid for shop.lid"), "{}", ran.err);
    let ran = tea(&[("payments.lid", "  match clock.within", "  swap pay with pay \"no\"\n  match clock.within")]).lidra(&["check", "shop.lid"]);
    assert!(ran.err.contains("a swap stands only in a tests file, which is shop.tests.lid for shop.lid"), "{}", ran.err);
}

// @spec TEST-005
#[test]
fn a_mock_is_exported_to_be_used_elsewhere() {
    shop_fails(&[("payments.tests.lid", "export mock", "mock")], &["the tests for Payments keep Bank to themselves. Put export before it there"]);
}

fn mock(text: &str) -> String {
    format!("{text}\n\ntest never_guesses: 1 == 1\n")
}

// @spec TEST-030, TEST-031
#[test]
fn a_service_has_an_answer_and_an_address() {
    has(&mock("mock Post at \"https://post.example.com\" {\n  state sent: Int = 0\n}"), &["Post needs action answer(request: Request) -> Answer"]);
    has(&mock("mock Post at \"https://post.example.com\" {\n  action answer(request: Text) -> Answer { Answer.text(request) }\n}"), &["Post needs action answer(request: Request) -> Answer"]);
    has(&mock("mock Post at \"post\" {\n  action answer(request: Request) -> Answer { Answer.text(request.address) }\n}"), &["a service's address starts with https:// or http://"]);
}

// @spec TEST-060
#[test]
fn a_swapped_function_is_called_in_its_place() {
    let body = |swap: &str| {
        format!(
            "test never_guesses {{
  {swap}
  const shop = main.start()
  shop.do(Press(\"Pay\"))
  shop.shows(\"No money.\")
}}

test never_guesses {{
  const shop = main.start()
  shop.do(Press(\"Pay\"))
  shop.shows(\"The bank did not answer.\")
}}
"
        )
    };
    assert_eq!(with(&body("swap pay with fn(_, _, _, _) { No(\"No money.\") } \"The bank is not what this test is about.\"")), "");
    // @spec TEST-061
    has(&body("swap pay with fn(_, _, _) { No(\"No money.\") } \"why\""), &["this place gives 4 values, but this function takes 3 values"]);
    has(&body("swap pay with fn(_, _, _, _) { 3 } \"why\""), &["this function should give a Paid"]);
    has(&body("swap pay with fn(_, _, _, _) { No(\"No money.\") }"), &["the reason in quotes"]);
    has(&body("swap pay with fn(_, _, _, _) { No(\"No money.\") } \"\""), &["the swap does not say why"]);
}

// @spec TEST-062
#[test]
fn a_test_cannot_swap_what_it_proves() {
    has("test paid_once {\n  swap jobs with fn(_) { [] } \"No.\"\n  main.start().shows(\"Pay\")\n}\n", &["jobs keeps paid_once, so a test of that rule cannot swap it"]);
}

// @spec TEST-063
#[test]
fn a_swap_comes_too_late_for_a_const() {
    let (file, from, to) = tests("test never_guesses {\n  swap price with fn() { 1 } \"No.\"\n  cost == 1\n}\n");
    shop_fails(&[(file, from, &to), ("shop.lid", "const tea =", "const cost = price()\nconst tea ="), ("shop.lid", "action start_paying", "fn price() -> Int { 4 }\n\naction start_paying")], &["cost is worked out with price before any test starts, so a swap comes too late for it"]);
}

// ---- Libraries ----

/// It says when it starts, which no test that swaps it may see.
const POST: &str = "\
console.error('post starts');
export class Transporter { constructor(host) { this.host = host } sendMail(mail) { throw new Error('the real one') } count() { throw new Error('the real one') } }
export const connect = (host) => new Transporter(host);
export const tidy = (text, { most, dots } = {}) => { throw new Error('the real one') };
export const sorted = (words, by) => { throw new Error('the real one') };
export const known = (about) => { throw new Error('the real one') };
";

const POST_TYPES: &str = "typings for js \"post\"

type Transporter

type Mail {
  address: Text
  about: Text
}

fn connect(host: Text) -> Transporter
fn Transporter.send_mail(mail: Mail)
fn Transporter.count() -> Int
fn tidy(text: Text, options { most: Int, dots: Text }) -> Text
fn sorted(words: List<Text>, by: fn(Text) -> Int) -> List<Text>
fn known(about: Any) -> Any
";

const RECEIPTS: &str = "module Receipts \"A person who paid can prove it.\"
  rule one_each \"Each payment gets one receipt.\"

import Mail, connect, tidy, sorted, known from js \"post\"
  access Network
  rule arrives \"A receipt that is sent arrives.\"

export fn receipt(who: Text) -> Text fails JSError keeps one_each {
  const by = try connect(\"post.example.com\")
  try by.send_mail(Mail(address: who, about: tidy(\"  Your receipt  \", dots: \"!\")))
  \"{try by.count()} sent\"
}

fn order(words: List<Text>) -> List<Text> fails JSError { try sorted(words, by: fn(word) { word.characters.count }) }

fn length(name: Text) -> Int fails JSError, WrongKind {
  const any = try known(Mail(address: name, about: \"\"))
  try Any.read(any)
}

fn run(terminal: system.Terminal) fails JSError, WrongKind {
  terminal.print(try receipt(\"Ann\"))
  terminal.print((try order([\"bb\", \"a\"])).join(\" \"))
  terminal.print((try length(\"Ann\")).to_text())
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError | WrongKind as problem => system.exit(1, saying: problem.message)
  }
}
";

const MOCK_POST: &str = "mock Post for js \"post\" {
  state sent: List<Mail> = []

  action Transporter.send_mail(mail: Mail) { sent = sent.add(mail) }

  action Transporter.count() -> Int { sent.count }

  action tidy(text: Text, most: Option<Int>, dots: Option<Text>) -> Text {
    const end = if most is None { dots else \"\" } else { \"?\" }
    \"{text.trimmed()}{end}\"
  }

  action sorted(words: List<Text>, by: fn(Text) -> Int) -> List<Text> { words.sorted_by(by) }

  action known(about: Mail) -> Int { about.address.characters.count }
}
";

/// What the tool says without what it fetches.
fn quiet(said: &str) -> String {
    said.lines().filter(|line| !line.starts_with("Fetching ")).map(|line| format!("{line}\n")).collect()
}

/// The program of receipts, whose mock and tests are these.
fn receipts(mock: &str, body: &str) -> Folder {
    let folder = Folder::with("project.lid", "project Receipts\n  needs node 22.0\n  js \"post\" 1.0.0 from \"post\"\n");
    for made in ["post", "typings"] {
        std::fs::create_dir(folder.0.join(made)).unwrap();
    }
    folder.write("post/package.json", r#"{"name":"post","version":"1.0.0","type":"module","exports":"./index.js"}"#);
    folder.write("post/index.js", POST);
    folder.write("typings/post.js.types.lid", POST_TYPES);
    folder.write("receipts.lid", RECEIPTS);
    folder.write("receipts.tests.lid", format!("tests for Receipts\n\n{mock}\n{body}"));
    folder
}

fn posted(mock: &str, body: &str) -> String {
    let ran = receipts(mock, body).lidra(&["check", "receipts.lid"]);
    format!("{}{}", quiet(&ran.err), if ran.code == 0 { "" } else { "failed" })
}

fn posts(mock: &str, body: &str, wanted: &[&str]) {
    let said = posted(mock, body);
    for wanted in wanted {
        assert!(said.contains(wanted), "wanted {wanted:?} in:\n{said}");
    }
}

// @spec TEST-052, TEST-053, TEST-051
#[test]
fn a_mock_stands_in_for_a_library() {
    let folder = receipts(
        MOCK_POST,
        "test one_each {
  const post = Post()
  swap js \"post\" with post
  receipt(\"Ann\") == \"1 sent\"
  receipt(\"Ben\") == \"2 sent\"
  post.sent == [Mail(address: \"Ann\", about: \"Your receipt!\"), Mail(address: \"Ben\", about: \"Your receipt!\")]
}

test one_each {
  swap js \"post\" with Post()
  const shop = main.start()
  shop.read() == [\"1 sent\", \"a bb\", \"3\"]
}
",
    );
    let fetched = folder.lidra(&["check", "receipts.lid"]);
    assert_eq!((fetched.code, quiet(&fetched.err).as_str()), (0, ""), "{}", fetched.out);
}

// @spec TEST-034, TEST-015
#[test]
fn a_mock_library_has_its_troubles() {
    let test = |trouble: &str, holds: &str| format!("test one_each {{\n  const post = Post()\n  swap js \"post\" with post\n  post.becomes({trouble})\n  {holds}\n}}\n");
    let said = "match receipt(\"Ann\") {\n    JSError(said) => said == ";
    let said = |what: &str| format!("{said}\"{what}\"\n    _ => false\n  }}");
    assert_eq!(posted(MOCK_POST, &test("Slow(by: 30.seconds)", "receipt(\"Ann\") == \"1 sent\"")), "");
    assert_eq!(posted(MOCK_POST, &test("Broken", &said("the mock is broken"))), "");
    assert_eq!(posted(MOCK_POST, &test("Down", &said("it was stopped while post ran connect"))), "");
    posts(MOCK_POST, &test("Fine", "receipt(\"Ann\") == \"2 sent\""), &["Post was asked:\n    connect(\"post.example.com\")", "Transporter.send_mail({\"address\":\"Ann\",\"about\":\"Your receipt!\"})", "Transporter.count()  1"]);
}

// @spec TEST-050
#[test]
fn a_mock_has_the_librarys_shapes() {
    let ends = "test one_each {\n  swap js \"post\" with Post()\n  receipt(\"Ann\") == \"1 sent\"\n}\n";
    let with = |action: &str| MOCK_POST.replace("  action Transporter.count() -> Int { sent.count }", action);
    posts(&with("  action Transporter.count() -> Text { \"1\" }"), ends, &["Transporter.count is not as post has it", "its shape: fn Transporter.count() -> Int"]);
    posts(&with("  action Transporter.count(all: Bool) -> Int { if all { 1 } else { 0 } }"), ends, &["its shape: fn Transporter.count() -> Int"]);
    posts(&with("  action Transporter.counts() -> Int { 1 }"), ends, &["the typings of post have no Transporter.counts", "try: Transporter.count"]);
    posts(&MOCK_POST.replace("js \"post\"", "js \"mail\""), ends, &["nothing here imports js \"mail\", so there is nothing to mock"]);
    posts(MOCK_POST, &ends.replace("js \"post\"", "js \"mail\""), &["Post is a mock of js \"post\", not of js \"mail\""]);
}

// @spec TEST-051
#[test]
fn a_test_that_needs_more_of_a_mock_fails() {
    let mock = MOCK_POST.replace("  action Transporter.count() -> Int { sent.count }\n\n", "");
    posts(&mock, "test one_each {\n  swap js \"post\" with Post()\n  receipt(\"Ann\") == \"1 sent\"\n}\n", &["Post has no action Transporter.count, and the program called it"]);
}

// @spec TEST-054
#[test]
fn no_test_reaches_the_network_by_accident() {
    let real = "test one_each: receipt(\"Ann\") == \"1 sent\"\n";
    posts("", real, &["this test can reach post, which may reach the network", "try: swap js \"post\" with a mock of it, or test real \"why\" under its import"]);
    let folder = receipts("", real);
    folder.write("receipts.lid", RECEIPTS.replace("  rule arrives", "  test real \"It only keeps what it is given.\"\n  rule arrives"));
    let ran = folder.lidra(&["check", "receipts.lid"]);
    assert!(ran.err.contains("the real one"), "{}", ran.err);
}

// @spec TEST-062
#[test]
fn a_test_cannot_swap_the_library_whose_rule_it_proves() {
    posts(MOCK_POST, "test arrives {\n  swap js \"post\" with Post()\n  receipt(\"Ann\") == \"1 sent\"\n}\n", &["arrives is a rule of what is imported from post, so a test of it cannot swap that"]);
}
