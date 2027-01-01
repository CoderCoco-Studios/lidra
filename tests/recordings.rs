//! Recordings of real services, and mocks held to them: docs/intent/testing.

mod common;
use common::*;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// A real service on this machine, which notes each request.
struct Real {
    port: u16,
    heard: Arc<Mutex<Vec<String>>>,
}

impl Real {
    /// Answers with what a function makes of a request and how many came before it: a
    /// status, more headers, and a body.
    fn new(answer: impl Fn(&str, usize) -> (u16, String, Vec<u8>) + Send + 'static) -> Real {
        let door = TcpListener::bind("127.0.0.1:0").unwrap();
        let (port, heard) = (door.local_addr().unwrap().port(), Arc::new(Mutex::new(vec![])));
        let notes = heard.clone();
        std::thread::spawn(move || {
            for stream in door.incoming() {
                let mut stream = stream.unwrap();
                let text = request(&mut stream);
                let before = notes.lock().unwrap().len();
                notes.lock().unwrap().push(text.clone());
                let (status, headers, body) = answer(&text, before);
                let _ = stream.write_all(format!("HTTP/1.1 {status} Said\r\nContent-Length: {}\r\nConnection: close\r\n{headers}\r\n", body.len()).as_bytes());
                let _ = stream.write_all(&body);
            }
        });
        Real { port, heard }
    }

    fn json(answer: impl Fn(usize) -> String + Send + 'static) -> Real {
        Real::new(move |_, before| (200, "Content-Type: application/json\r\n".into(), answer(before).into_bytes()))
    }

    fn count(&self) -> usize {
        self.heard.lock().unwrap().len()
    }
}

fn request(stream: &mut TcpStream) -> String {
    let mut got = Vec::new();
    let mut room = [0; 65536];
    loop {
        let size = stream.read(&mut room).unwrap_or(0);
        got.extend_from_slice(&room[..size]);
        let text = String::from_utf8_lossy(&got).into_owned();
        let length = text.to_lowercase().split("content-length: ").nth(1).map_or(0, |rest| rest.lines().next().unwrap().parse::<usize>().unwrap());
        if size == 0 || text.find("\r\n\r\n").is_some_and(|at| got.len() >= at + 4 + length) {
            return text;
        }
    }
}

const BANK: &str = r#"module Shop "Know what is in the bank."
  rule tells_truth "The balance shown is the one the bank gives."

type Balance { amount: Int }

const bank = "https://bank.example.com"

fn balance(net: system.Network, key: Text) -> Int fails NetworkError, NotText, BadJson {
  const asked = Request.to(address: "{bank}/balance?of=ann", headers: ["x-key": key, "Authorization": "Bearer {key}"])
  const answer = try net.ask(asked)
  const read: Balance = try Json.read(answer.body.to_text())
  read.amount
}

fn pay(net: system.Network, amount: Int) -> Int fails NetworkError {
  const asked = Request.to(address: "{bank}/payments", method: "POST", body: Json.write(Balance(amount)).bytes)
  const answer = try net.ask(asked)
  answer.status
}
"#;

/// The bank's own program, with tests whose recording is of this address.
fn bank(real: &Real, tests: &str) -> Folder {
    let there = format!("http://127.0.0.1:{}", real.port);
    let folder = Folder::with("shop.lid", BANK.replace("https://bank.example.com", &there));
    folder.write("shop.tests.lid", format!("tests for Shop\n\n{}", tests.replace("THERE", &there)));
    folder
}

const ONE: &str = r#"test tells_truth {
  const real = Recording(name: "bank", at: "THERE")
  const net = system.Network.mock(services: [real])
  balance(net, key: "k") == 10
}
"#;

fn passes(folder: &Folder, args: &[&str]) -> String {
    let ran = folder.lidra(args);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{}", ran.out);
    ran.out
}

fn fails(folder: &Folder, args: &[&str], wanted: &[&str]) {
    let ran = folder.lidra(args);
    assert_ne!(ran.code, 0, "{}", ran.out);
    for wanted in wanted {
        assert!(ran.err.contains(wanted), "wanted {wanted:?} in:\n{}", ran.err);
    }
}

fn recording(folder: &Folder) -> String {
    std::fs::read_to_string(folder.0.join("recordings/bank.json")).expect("a recording")
}

// @spec TEST-040, TEST-041, TEST-042
#[test]
fn a_service_is_recorded_once_and_then_answers_from_the_file() {
    let real = Real::json(|_| "{\"amount\":10}".into());
    let folder = bank(&real, ONE);
    fails(&folder, &["check", "shop.lid"], &["the recording bank does not hold GET /balance?of=ann", "lidra record shop.lid bank"]);
    assert_eq!(real.count(), 0);
    assert_eq!(passes(&folder, &["record", "shop.lid", "bank"]), "Recorded 1 request of 1 test in recordings/bank.json\n");
    assert_eq!(real.count(), 1);
    let kept = recording(&folder);
    assert!(kept.contains("\"path\":\"/balance?of=ann\"") && kept.contains("\"status\":200") && kept.contains("\"recorded\":\"20"), "{kept}");
    assert!(passes(&folder, &["check", "shop.lid"]).contains("(1 run)"));
    assert_eq!(real.count(), 1);
    // The mode is the tool's alone to set.
    let ran = ran(folder.command().args(["check", "shop.lid", "--all"]).env("LIDRA_RECORD", "bank"));
    assert_eq!((ran.code, real.count()), (0, 1), "{}", ran.err);
}

// @spec TEST-040
#[test]
fn a_recording_answers_in_the_order_it_was_told() {
    let real = Real::json(|before| format!("{{\"amount\":{}}}", 10 + before));
    let folder = bank(
        &real,
        r#"test tells_truth {
  const net = system.Network.mock(services: [Recording(name: "bank", at: "THERE")])
  balance(net, key: "k") == 10
  pay(net, amount: 3) == 200
  balance(net, key: "k") == 12
}
"#,
    );
    passes(&folder, &["record", "shop.lid", "bank"]);
    passes(&folder, &["check", "shop.lid"]);
    assert_eq!(real.count(), 3);
    assert_eq!(recording(&folder).lines().count(), 5);
    folder.write("shop.tests.lid", std::fs::read_to_string(folder.0.join("shop.tests.lid")).unwrap().replace("amount: 3", "amount: 4"));
    fails(&folder, &["check", "shop.lid"], &["does not hold POST /payments  {\"amount\":4}"]);
}

// @spec TEST-043, TEST-044
#[test]
fn a_recording_holds_no_secret() {
    let real = Real::new(|asked, _| {
        let known = asked.contains("x-key: s3cr3t/Value") && asked.contains("Authorization: Bearer s3cr3t/Value");
        let body = if known { "{\"amount\":10,\"for\":\"s3cr3t/Value\",\"also\":\"s3cr3t\\/Value\"}" } else { "{\"amount\":0}" };
        (200, "Set-Cookie: session=abc\r\nX-Echo: s3cr3t/Value\r\n".into(), body.into())
    });
    let tests = ONE.replace("at: \"THERE\"", "at: \"THERE\", keys: [\"BANK_KEY\"]").replace("key: \"k\"", "key: \"\\{BANK_KEY\\}\"");
    let folder = bank(&real, &tests);
    let mut record = folder.command();
    let done = ran(record.args(["record", "shop.lid", "bank"]).env_remove("BANK_KEY"));
    assert!(done.code == 1 && done.err.contains("BANK_KEY is not set"), "{}", done.err);
    assert!(!folder.0.join("recordings").exists());
    let done = ran(folder.command().args(["record", "shop.lid", "bank"]).env("BANK_KEY", "s3cr3t/Value"));
    assert_eq!((done.code, done.err.as_str()), (0, ""));
    let kept = recording(&folder);
    assert!(!kept.contains("s3cr3t"), "{kept}");
    assert!(kept.contains("\"x-key\":\"{BANK_KEY}\"") && kept.to_lowercase().contains("\"x-echo\":\"{bank_key}\""), "{kept}");
    let small = kept.to_lowercase();
    assert!(!small.contains("cookie") && !small.contains("authorization") && !small.contains("session=abc"), "{kept}");
    passes(&folder, &["check", "shop.lid"]);
    assert_eq!(real.count(), 1);
}

// @spec TEST-040
#[test]
fn bytes_that_are_no_text_are_kept_too() {
    let real = Real::new(|_, _| (201, String::new(), vec![0, 255, 7]));
    let folder = bank(
        &real,
        r#"test tells_truth {
  const net = system.Network.mock(services: [Recording(name: "bank", at: "THERE")])
  const answer = net.ask(Request.to(address: "THERE/photo", method: "PUT", body: Bytes.from_hex("ff00")))
  answer.status == 201
  answer.body.to_hex() == "00ff07"
}
"#,
    );
    passes(&folder, &["record", "shop.lid", "bank"]);
    passes(&folder, &["check", "shop.lid"]);
    assert_eq!(real.count(), 1);
}

// A test's clock stands still while the real service takes its time.
// @spec TEST-040
#[test]
fn a_slow_real_service_is_waited_for() {
    let real = Real::new(|_, _| {
        std::thread::sleep(Duration::from_millis(400));
        (200, String::new(), b"{\"amount\":10}".to_vec())
    });
    let folder = bank(
        &real,
        r#"test tells_truth {
  const net = system.Network.mock(services: [Recording(name: "bank", at: "THERE")])
  const found = system.Clock.mock().within(limit: 10.seconds, do: fn() { try balance(net, key: "k") })
  found == 10
}
"#,
    );
    passes(&folder, &["record", "shop.lid", "bank"]);
}

// @spec TEST-040
#[test]
fn what_cannot_be_recorded_is_said() {
    let real = Real::json(|_| "{\"amount\":11}".into());
    let folder = bank(&real, ONE);
    fails(&folder, &["record", "shop.lid", "bnk"], &["no test of shop.lid uses a recording called bnk", "bank"]);
    // What the service said is kept, though the test expected something else.
    fails(&folder, &["record", "shop.lid", "bank"], &["gave 11", "expected 10"]);
    assert!(recording(&folder).contains("11"));
    let before = recording(&folder);
    // One that cannot be reached leaves the last recording as it was.
    let tests = std::fs::read_to_string(folder.0.join("shop.tests.lid")).unwrap();
    let gone = format!("http://127.0.0.1:{}", real.port);
    folder.write("shop.tests.lid", tests.replace(&gone, "http://127.0.0.1:1"));
    folder.write("shop.lid", BANK.replace("https://bank.example.com", "http://127.0.0.1:1"));
    fails(&folder, &["record", "shop.lid", "bank"], &["http://127.0.0.1:1/balance?of=ann could not be used"]);
    assert_eq!(recording(&folder), before);
    folder.write("shop.tests.lid", tests.replace("name: \"bank\"", "name: [\"bank\"].join(\"\")"));
    fails(&folder, &["check", "shop.lid"], &["a recording's name is written out"]);
    folder.write("shop.tests.lid", tests.replace("name: \"bank\"", "name: \"../bank\""));
    fails(&folder, &["check", "shop.lid"], &["a recording's name is written out in small letters, digits, _ and -"]);
}

// @spec TEST-040
#[test]
fn a_recording_is_only_for_tests() {
    let folder = Folder::with("shop.lid", BANK.replace("fn balance(", "fn odd() -> Bool {\n  const _ = Recording(name: \"bank\", at: \"https://a.example\")\n  true\n}\n\nfn balance("));
    fails(&folder, &["check", "shop.lid"], &["only a test or a test fn makes a Recording"]);
}

const LIKE: &str = r#"mock Bank at "THERE" like "bank" {
  state paid: List<Int> = []

  action answer(request: Request) -> Answer {
    if request.method == "POST" {
      paid = paid.add(1)
      return Answer(status: 201, headers: [:], body: "paid".bytes)
    }
    Answer.text("\{\"amount\":{paid.count},\"names\":[\"Bo\"],\"in\":\{\"euro\":true\}\}")
  }
}

test tells_truth {
  const net = system.Network.mock(services: [Bank()])
  balance(net, key: "k") == 0
}

test tells_truth {
  const net = system.Network.mock(services: [Recording(name: "bank", at: "THERE")])
  balance(net, key: "k") == 10
  pay(net, amount: 2) == 201
}
"#;

// @spec TEST-045, TEST-071
#[test]
fn a_mock_is_held_to_its_recording() {
    let real = Real::new(|asked, _| if asked.starts_with("POST") { (201, String::new(), b"done".to_vec()) } else { (200, String::new(), b"{\"in\":{\"euro\":false},\"amount\":10,\"names\":[\"Ann\",\"Cy\"]}".to_vec()) });
    let folder = bank(&real, LIKE);
    fails(&folder, &["check", "shop.lid"], &["there is no recording called bank", "try: lidra record shop.lid bank"]);
    passes(&folder, &["record", "shop.lid", "bank"]);
    passes(&folder, &["check", "shop.lid"]);
    assert!(passes(&folder, &["check", "shop.lid"]).contains("(unchanged)"));
    let intent = passes(&folder, &["intent", "shop.lid"]);
    assert!(intent.contains("with mock Bank at http://127.0.0.1:") && intent.contains(", like the recording bank of 20"), "{intent}");
    assert!(intent.contains("with the recording bank of 20"), "{intent}");
    // What is asked of the mock changes with the recording.
    let kept = recording(&folder);
    let changed = |from: &str, to: &str, wanted: &str| {
        assert!(kept.contains(from), "{from} is not in {kept}");
        std::fs::write(folder.0.join("recordings/bank.json"), kept.replace(from, to)).unwrap();
        fails(&folder, &["check", "shop.lid"], &[&format!("Bank is not like the recording bank: {wanted}")]);
    };
    changed("\"status\":201", "\"status\":402", "POST /payments was answered with status 402, and Bank gives 201");
    changed("\\\"amount\\\":10", "\\\"amount\\\":\\\"10\\\"", "in the answer to GET /balance?of=ann, amount is a text, and Bank gives a number");
    changed("\\\"euro\\\":false", "\\\"yen\\\":false", "in the answer to GET /balance?of=ann, in.yen is there, and Bank gives none");
    changed("\\\"amount\\\":10,", "", "in the answer to GET /balance?of=ann, there is no amount, and Bank gives one");
    changed("\\\"Ann\\\"", "7", "in the answer to GET /balance?of=ann, names[0] is a number, and Bank gives a text");
    changed("\"answer\":\"done\"", "\"answer\":\"[]\"", "in the answer to POST /payments, the whole is a list, and Bank gives plain text");
    std::fs::write(folder.0.join("recordings/bank.json"), "nonsense").unwrap();
    fails(&folder, &["check", "shop.lid"], &["recordings/bank.json is not a recording"]);
}

// @spec TEST-070
#[test]
fn what_tests_lean_on_is_listed() {
    let folder = Folder::with("shop.lid", BANK);
    folder.write(
        "shop.tests.lid",
        r#"tests for Shop

mock Bank at "https://bank.example.com" {
  action answer(_: Request) -> Answer { Answer.text("\{\"amount\":5\}") }
}

test fn mocked() -> system.Network { system.Network.mock(services: [Bank()]) }

test tells_truth {
  swap pay with fn(_, _) { 200 } "Nobody pays here."
  balance(net: mocked(), key: "k") == 5
}

test tells_truth {
  balance(net: system.Network.mock(answers: ["https://bank.example.com/balance?of=ann": "\{\"amount\":7\}"]), key: "k") == 7
}
"#,
    );
    let intent = passes(&folder, &["intent", "shop.lid"]);
    let wanted = "    proved by the tests on lines 9 of shop.tests.lid and 14 of shop.tests.lid\n      with mock Bank at https://bank.example.com, from memory\n      with pay swapped: Nobody pays here.\n";
    assert!(intent.contains(wanted), "{intent}");
}
