//! Programs that are part of a web page: docs/intent/wasm.

mod common;
#[path = "page/driven.rs"]
mod driven;
use common::*;
use driven::*;
use std::process::Command;

/// An app whose buttons each start a job of that name. What follows is `does`, which runs
/// the job and tells the page what to add.
const APP: &str = "app Try \"Try something.\"
  state wanted: List<Text> = []
  state said: List<Text> = []

action ask(job: Text) { wanted = [job] }

action add(words: Text) { said = said.add(words) }

fn jobs(now: Try) -> List<Text> { now.wanted }

view Front(now: Try) {
  Page(title: \"Trying\") {
    for name in [\"One\", \"Two\", \"Three\", \"Four\"] keyed name { Button(label: name, press: ask(name)) }
    Button(label: \"Say\", press: add(\"said\"))
    for at, words in now.said keyed at { Words(words) }
  }
}
";

/// The app, with a `main` that is given these kinds of access beside the screen.
fn app(access: &str, does: &str) -> String {
    let given: String = access.split(", ").filter(|one| !one.is_empty()).map(|one| format!(", {0}: {0}", one.split(':').next().unwrap())).collect();
    let taken = if access.is_empty() { String::new() } else { format!(", {access}") };
    format!("{APP}\n{does}\nfn main(screen: system.Screen{taken}) {{\n  screen.run(Front, jobs, work: fn(job, tell) {{\n    add(does(job, tell: tell{given}))\n  }})\n}}\n")
}

fn paged(code: &str, script: &str) {
    paged_in(&Folder::with("try.lid", code), "try", script);
}

// @spec WASM-002, WASM-020, WASM-027, LAYER-040
#[test]
fn a_page_needs_only_its_own_files() {
    let folder = Folder::with("calculator_screen.lid", include_str!("../examples/calculator_screen.lid"));
    paged_in(&folder, "calculator_screen", "
  const page = await open();
  for (const key of ['7', '×', '6', '=']) await page.press(key);
  await page.shows('Calculator', 'Total: 42');
  assert.equal(await page.title(), 'Calculator');
  assert.deepEqual([...new Set(app.asked)].sort(), ['/', '/files.js', '/host.js', '/page.css', '/page.js', '/program.wasm', '/turns.js', '/worker.js', '/zones.js']);
  assert.deepEqual(page.troubles, []);
  // The page may load nothing from elsewhere, not even a picture.
  const blocked = await page.evaluate(() => new Promise((go) => {
    addEventListener('securitypolicyviolation', ({ effectiveDirective }) => go(effectiveDirective));
    document.body.append(Object.assign(new Image(), { src: 'https://pictures.example.com/a.png' }));
  }));
  assert.equal(blocked, 'img-src');
");
}

// @spec WASM-022, TOG-024, TOG-030
#[test]
fn tasks_that_wait_do_so_at_the_same_time() {
    let does = "fn slow(clock: system.Clock, name: Text) -> Text {
  clock.wait(300.milliseconds)
  name
}
fn does(job: Text, tell: fn(Action), clock: system.Clock) -> Text {
  match job {
    \"One\" => {
      const start = clock.now()
      together {
        const a = slow(clock, name: \"a\")
        const b = slow(clock, name: \"b\")
        const c = slow(clock, name: \"c\")
      }
      const quick = if clock.now() - start < 800.milliseconds { \"quick\" } else { \"slow\" }
      \"{a}{b}{c} {quick}\"
    }
    \"Two\" => {
      const queue: Queue<Int> = Queue(limit: 2)
      together {
        fill(queue)
        const sum = total(queue)
      }
      \"sum {sum}\"
    }
    \"Three\" => {
      match clock.within(limit: 100.milliseconds, do: fn() { slow(clock, name: \"late\") }) {
        it => tell(add(it))
        TooSlow => tell(add(\"too slow\"))
      }
      match clock.within(limit: 100.milliseconds, do: fn() { endless() }) {
        n => \"{n}\"
        TooSlow => \"never ends\"
      }
    }
    _ => [1, 2, 3].map_together(fn(n) { n * n }).map(fn(n) { \"{n}\" }).join(\" \")
  }
}
fn endless() -> Int {
  var count = 0
  while count >= 0 { count = (count + 1).bit_and(1023) }
  count
}
fn fill(queue: Queue<Int>) {
  for n in 1 to 100 { queue.put(n) }
  queue.finish()
}
fn total(queue: Queue<Int>) -> Int {
  var sum = 0
  for n in queue { sum += n }
  sum
}
";
    paged(&app("clock: system.Clock", does), "
  const page = await open();
  for (const [name, ...says] of [['One', 'abc quick'], ['Two', 'sum 5050'], ['Three', 'too slow', 'never ends'], ['Four', '1 4 9']]) {
    await page.press(name);
    await page.shows(...says);
  }
  assert.deepEqual(page.troubles, []);
");
}

// @spec WASM-021
#[test]
fn a_page_answers_while_its_program_works() {
    let does = "fn does(job: Text, tell: fn(Action)) -> Text {
  tell(add(\"{job} begins\"))
  var count = 0
  while count >= 0 { count = (count + 1).bit_and(1023) }
  \"over\"
}
";
    paged(&app("", does), "
  const page = await open();
  await page.press('One');
  await page.shows('One begins');
  for (let n = 1; n < 6; n++) {
    await page.press('Say');
    await until(async () => (await page.read()).filter((line) => line === 'said').length === n, 'an answer');
  }
");
}

// @spec WASM-023
#[test]
fn files_stay_in_the_browser_for_this_page() {
    let does = "fn does(job: Text, tell: fn(Action), files: system.Files) -> Text {
  tell(add(job))
  match worked(job, files) {
    words => words
    NoSuchFile as e => \"failed: {e.message}\"
    FileError as e => \"failed: {e.message}\"
  }
}
fn worked(job: Text, files: system.Files) -> Text fails NoSuchFile, FileError {
  match job {
    \"One\" => {
      try files.write_text(name: \"notes/a.txt\", text: \"first\")
      try files.write_text(name: \"notes/a.txt\", text: \"second\")
      try with more = files.add_to(\"notes/a.txt\") { try more.write_line(\", third\") }
      try files.copy(from: \"notes/a.txt\", to: \"kept/deep/a.txt\")
      try files.move(from: \"kept/deep/a.txt\", to: \"kept/b.txt\")
      const mine = files.of_app(\"Try\")
      try mine.write_text(name: \"c.txt\", text: \"own\")
      const names = (try files.list(\"kept\")).sorted().join(\" \")
      const size = (try files.about(\"notes/a.txt\")).size
      \"{names} {size}\"
    }
    \"Two\" => {
      const back = try files.read_text(\"notes/a.txt\")
      const own = try files.of_app(\"Try\").read_text(\"c.txt\")
      \"{back.trimmed()} {own}\"
    }
    \"Three\" => {
      try files.inside(\".\").remove_all(\"notes\")
      const left = (try files.list(\".\")).sorted().join(\" \")
      try files.remove(\"notes/a.txt\")
      left
    }
    _ => {
      const there = if try files.exists(\"notes\") { \"yes\" } else { \"no\" }
      \"there {there}\"
    }
  }
}
";
    let folder = Folder::with("try.lid", app("files: system.Files", does));
    paged_in(&folder, "try", "
  const page = await open();
  await page.press('Two');
  await until(async () => /failed: .*a.txt/.test(await page.read()), 'no such file');
  await page.press('One');
  await page.shows('b.txt deep 14');
  await page.reload();
  await page.press('Two');
  await page.shows('second, third own');
  // Another page of the same site has its own.
  const built = `${folder}/try_page`;
  const names = fs.readdirSync(built);
  fs.mkdirSync(`${built}/other`);
  for (const name of names) fs.copyFileSync(`${built}/${name}`, `${built}/other/${name}`);
  const [address, other] = [await app.address, await page.context().newPage()];
  await other.goto(address.replace('/#', '/other/index.html'));
  await other.getByRole('button', { name: 'Four' }).click();
  await other.getByText('there no').waitFor();
  await page.press('Three');
  await until(async () => /failed: .*a.txt/.test(await page.read()), 'removed').catch(async () => assert.fail(JSON.stringify(await page.read())));
  assert.deepEqual(page.troubles, []);
");
}

// @spec WASM-024, WASM-027
#[test]
fn the_network_is_the_browsers() {
    let does = "fn does(job: Text, tell: fn(Action), net: system.Network) -> Text {
  tell(add(job))
  const near = net.only(\"localhost:PORT\")
  match worked(job, net, near) {
    words => words
    NetworkError as e => e.why
  }
}
fn worked(job: Text, net: system.Network, near: system.Network) -> Text fails NetworkError {
  match job {
    \"One\" => {
      const answer = try near.ask(Request(address: \"http://localhost:PORT/echo\", method: \"PUT\", headers: [\"X-Own\": \"mine\"], body: \"sent\".bytes))
      const own = answer.headers[\"x-back\"] else \"none\"
      const body = match answer.body.to_text() {
        words => words
        NotText => \"\"
      }
      \"{answer.status} {own} {body}\"
    }
    \"Two\" => try net.get(\"http://localhost:PORT/closed\")
    \"Three\" => try near.get(\"http://127.0.0.1:PORT/echo\")
    _ => try near.get(\"http://localhost:PORT/away\")
  }
}
";
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port().to_string();
    paged(&app("net: system.Network", does).replace("PORT", &port), &"
  const asked = [];
  const host = require('http').createServer((asks, to) => {
    asked.push(`${asks.headers.host}${asks.url} ${asks.method}`);
    const open = { 'access-control-allow-origin': '*', 'access-control-allow-headers': '*', 'access-control-allow-methods': '*', 'access-control-expose-headers': '*' };
    if (asks.method === 'OPTIONS') return to.writeHead(204, open).end();
    if (asks.url === '/away') return to.writeHead(302, { ...open, location: 'http://127.0.0.1:PORT/echo' }).end();
    let body = '';
    asks.on('data', (some) => (body += some)).on('end', () => to.writeHead(asks.url === '/closed' ? 200 : 201, asks.url === '/closed' ? {} : { ...open, 'x-back': asks.headers['x-own'] || '' }).end(body));
  });
  await new Promise((go) => host.listen(PORT, go));
  const page = await open();
  await page.press('One');
  await page.shows('201 mine sent');
  await page.press('Two');
  await until(async () => /does not let pages of other sites ask it/.test(await page.read()), 'why');
  await page.press('Three');
  await page.shows('only localhost:PORT may be reached here');
  await page.press('Four');
  await until(async () => /or it leads to another address/.test(await page.read()), 'why not');
  assert.ok(!asked.some((one) => one.startsWith('127.0.0.1')), asked.join());
  host.close();
".replace("PORT", &port));
}

// @spec WASM-024
#[test]
fn a_line_stays_open_from_a_page() {
    let does = "fn does(job: Text, tell: fn(Action), net: system.Network) -> Text {
  tell(add(job))
  match talk(net, tell) {
    words => words
    NetworkError as e => e.why
  }
}
fn talk(net: system.Network, tell: fn(Action)) -> Text fails NetworkError {
  try with line = net.connect(\"ws://localhost:PORT/\") {
    try line.send(\"Hé\")
    for message in try line.messages() { tell(add(message)) }
  }
  \"closed\"
}
";
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port().to_string();
    paged(&app("net: system.Network", does).replace("PORT", &port), &"
  const page = await open();
  await page.press('One');
  await page.shows('nothing answers there, or it does not keep a line open');
  const host = require('http').createServer().on('upgrade', (asks, line) => {
    const proof = require('crypto').createHash('sha1').update(asks.headers['sec-websocket-key'] + '258EAFA5-E914-47DA-95CA-C5AB0DC85B11').digest('base64');
    line.write(`HTTP/1.1 101 Switching Protocols\\r\\nUpgrade: websocket\\r\\nConnection: Upgrade\\r\\nSec-WebSocket-Accept: ${proof}\\r\\n\\r\\n`);
    line.once('data', (some) => {
      const size = some[1] & 127, said = some.subarray(6, 6 + size).map((byte, at) => byte ^ some[2 + (at & 3)]);
      line.write(Buffer.concat([Buffer.from([129, size]), said, Buffer.from([129, 3]), Buffer.from('two'), Buffer.from([136, 0])]));
    });
  });
  await new Promise((go) => host.listen(PORT, go));
  await page.press('Two');
  await page.shows('Hé', 'two', 'closed');
  host.close();
".replace("PORT", &port));
}

// @spec WASM-010, TIME-031
#[test]
fn a_page_knows_the_time_zones() {
    let does = "fn does(job: Text, tell: fn(Action), clock: system.Clock) -> Text {
  tell(add(job))
  match clock.zone_of(\"Europe/Paris\") {
    paris => for seconds in [1799136000, 1783000000, 0] { tell(add(Time.from_unix(seconds).in_zone(paris).to_text(as: \"year-month-day hour:minute offset\"))) }
    NoSuchZone as e => tell(add(e.message))
  }
  match clock.zone_of(\"Mars/Base\") {
    _ => tell(add(\"found\"))
    NoSuchZone as e => tell(add(e.message))
  }
  clock.zone().name
}
";
    paged(&app("clock: system.Clock", does), "
  const page = await open(undefined, { timezoneId: 'Asia/Tokyo' });
  await page.press('One');
  await page.shows('Asia/Tokyo');
  const read = await page.read();
  assert.ok(read.some((line) => line === '1970-1-1 1:00 +01:00'), read.join('; '));
  assert.ok(read.some((line) => line.endsWith('+02:00')), read.join('; '));
  assert.ok(read.some((line) => /Mars.Base/.test(line)), read.join('; '));
");
}

// @spec WASM-025, WASM-026
#[test]
fn a_page_says_why_it_cannot_go_on() {
    let does = "fn does(job: Text, tell: fn(Action)) -> Text {\n  tell(add(job))\n  job\n}\n\nfn broken(n: Int) -> Text {\n  if n == 0 { bug \"There is no <b>such</b> thing.\" }\n  \"\"\n}\n";
    let code = app("", does).replace("for at, words in now.said", "Words(broken(now.said.count))\n    for at, words in now.said");
    paged(&code, "
  const page = await open();
  await until(() => page.evaluate(() => /There is no <b>such<.b> thing/.test(document.getElementById('ended')?.innerText)), 'the bug');
  assert.match(app.err, /There is no <b>such/);
  const context = await browser.newContext();
  await context.addInitScript(() => { delete WebAssembly.Suspending; });
  const old = await context.newPage();
  await old.goto(await app.address);
  await old.getByText('This page needs a newer browser: Chrome or Edge 137, Firefox 153, Safari 27').waitFor();
");
}

// @spec WASM-010
#[test]
fn what_a_program_prints_is_in_the_console() {
    let code = app("clock: system.Clock", "fn does(job: Text, tell: fn(Action), clock: system.Clock) -> Text {\n  clock.wait(1.milliseconds)\n  tell(add(job))\n  job\n}\n").replace("fn main(screen: system.Screen, clock: system.Clock) {\n", "fn main(screen: system.Screen, clock: system.Clock, terminal: system.Terminal) {\n  terminal.print(\"hello, größe\")\n").replace("  screen.run(Front,", "  clock.wait(1.milliseconds)\n  screen.run(Front,");
    paged(&code, "
  const page = await open();
  await page.shows('Trying');
  await until(() => /hello, größe\\n/.test(app.out), 'what it printed');
");
}

/// Runs `lidra run try.lid --on web`, and a test on what it shows.
fn shown(folder: &Folder, script: &str) {
    folder.write("script.js", script);
    driven::opens(folder);
    let mut words = vec![];
    let go = folder.0.join(format!("go{}", std::env::consts::EXE_SUFFIX));
    if cfg!(windows) {
        std::fs::copy(env!("CARGO_BIN_EXE_lidra"), &go).unwrap();
        words = vec!["run", "try.lid", "--on", "web"];
    } else {
        let paths = format!("{}:{}", folder.0.display(), std::env::var("PATH").unwrap());
        folder.write("go", format!("#!/bin/sh\nPATH='{paths}' LIDRA_CACHE='{}' exec '{}' run try.lid --on web\n", env!("CARGO_TARGET_TMPDIR"), env!("CARGO_BIN_EXE_lidra")));
        assert!(Command::new("chmod").arg("+x").arg(&go).status().unwrap().success());
    }
    let drive = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/page/drive.js");
    let ran = ran(Command::new("node").arg(drive).arg(go).arg(folder.0.join("script.js")).args(words).env("LIDRA_CACHE", env!("CARGO_TARGET_TMPDIR")));
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
}

// @spec WASM-003
#[test]
fn one_command_shows_the_page() {
    let does = "fn does(job: Text, tell: fn(Action), files: system.Files) -> Text {
  tell(add(job))
  match kept(files, job) {
    words => words
    NoSuchFile as e => \"failed: {e.message}\"
    FileError as e => \"failed: {e.message}\"
  }
}
fn kept(files: system.Files, job: Text) -> Text fails NoSuchFile, FileError {
  const old = if try files.exists(\"kept\") { try files.read_text(\"kept\") } else { \"\" }
  try files.write_text(name: \"kept\", text: \"{old}{job}.\")
  try files.read_text(\"kept\")
}
";
    let folder = Folder::with("try.lid", app("files: system.Files", does));
    shown(&folder, "
  const page = await open();
  await page.press('One');
  await page.shows('One.');
  const address = await app.address;
  assert.match(app.out, /^Showing Try at http:\\/\\/127\\.0\\.0\\.1:\\d+\\/\\n$/);
  assert.equal(fs.readFileSync(`${folder}/opened.txt`, 'utf8'), address);
  const kind = async (name, headers) => { const came = await fetch(address + name, { headers }); return [came.status, came.headers.get('content-type'), (await came.arrayBuffer()).byteLength]; };
  const whole = await kind('program.wasm');
  assert.deepEqual(whole.slice(0, 2), [200, 'application/wasm']);
  assert.deepEqual(await kind('program.wasm', { range: 'bytes=2-5' }), [206, 'application/wasm', 4]);
  assert.deepEqual(await kind('program.wasm', { range: 'bytes=-3' }), [206, 'application/wasm', 3]);
  assert.equal((await kind('try.lid'))[0], 404);
  assert.equal((await kind('%2e%2e/try.lid'))[0], 404);
  app.child.kill('SIGINT');
  await app.ended;
  // The browser keeps files by address, so the next run has the same one.
  const again = start();
  assert.equal(await again.address, address);
  await page.reload();
  await page.press('Two');
  await page.shows('One.Two.');
  again.child.kill('SIGINT');
");
    assert!(!folder.names().iter().any(|name| name.ends_with("_page")));
}

// @spec WASM-003, WASM-005
#[test]
fn what_cannot_be_a_page_is_not_shown() {
    let folder = Folder::with("try.lid", app("programs: system.Programs", "fn does(job: Text, tell: fn(Action), programs: system.Programs) -> Text {\n  tell(add(job))\n  match programs.run(\"ls\") {\n    ran => ran.printed\n    ProgramError as e => e.message\n  }\n}\n"));
    let ran = folder.lidra(&["run", "try.lid", "--on", "web"]);
    assert_eq!(ran.code, 1);
    assert!(ran.err.contains("a web page cannot start other programs"), "{}", ran.err);
}

// @spec WASM-040, WASM-022
#[test]
fn libraries_are_sealed_inside_a_page_too() {
    let folder = Folder::new();
    folder.write("box.h", "int more(int it);\nvoid crash(void);\nint endless(int it);\n");
    folder.write("box.c", "static int all;\nint more(int it) { return all += it; }\nvoid crash(void) { *(volatile int *)-64 = 1; }\nint endless(int it) { volatile int now = it; while (now >= 0) now = (now + 1) & 1023; return now; }\n");
    std::fs::create_dir(folder.0.join("typings")).unwrap();
    folder.write("typings/box.h.c.types.lid", "typings for c \"box.h\"\n\nfn more(it: Int32) -> Int32\nfn crash()\nfn endless(it: Int32) -> Int32\n");
    std::fs::create_dir_all(folder.0.join("thing/src")).unwrap();
    folder.write("thing/Cargo.toml", "[package]\nname = \"thing\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    folder.write("thing/src/lib.rs", "pub fn picked(all: Vec<String>, keep: impl Fn(&str) -> bool) -> Vec<String> { all.into_iter().filter(|one| keep(one)).collect() }\n");
    folder.write("project.lid", "project Try\n  rust \"thing\" 0.1.0 from \"thing\"\n");
    let does = "fn does(job: Text, tell: fn(Action), clock: system.Clock) -> Text {
  match job {
    \"One\" => {
      tell(add(\"started\"))
      together {
        const slow = slowly(clock)
        const sum = sums(clock)
      }
      \"{slow} {sum}\"
    }
    \"Two\" => {
      var said = \"fine\"
      match crash() {
        CError as why => { said = \"no: {why.message}\" }
      }
      said
    }
    _ => match clock.within(limit: 200.milliseconds, do: fn() { on_and_on() }) {
      n => \"{n}\"
      TooSlow => \"never ends\"
    }
  }
}

fn slowly(clock: system.Clock) -> Text {
  match picked(all: [\"a\", \"b\", \"c\"], keep: fn(one) {
    clock.wait(50.milliseconds)
    one != \"b\"
  }) {
    RustError as why => why.message
    all => all.join(\"\")
  }
}

fn sums(clock: system.Clock) -> Int32 {
  var sum: Int32 = 0
  for _ in 1 to 10 {
    match more(1) {
      CError => {}
      now => { sum = now }
    }
    clock.wait(10.milliseconds)
  }
  sum
}

fn on_and_on() -> Int32 {
  match endless(1) {
    CError => 0
    n => n
  }
}
";
    let code = app("clock: system.Clock", does).replacen("  state said: List<Text> = []\n", "  state said: List<Text> = []\n\nimport more, crash, endless from c \"box.h\"\nimport picked from rust \"thing\"\n\n", 1);
    folder.write("try.lid", code);
    let checked = folder.lidra(&["check", "try.lid"]);
    assert_eq!(checked.code, 0, "{}{}", checked.out, checked.err);
    paged_in(&folder, "try", "
  const page = await open();
  for (const [name, says] of [['One', 'ac 10'], ['Two', 'no: box.h reached outside its memory while it ran crash'], ['Three', 'never ends'], ['One', 'ac 10']]) {
    await page.press(name);
    await page.shows(says);
  }
  assert.deepEqual(page.troubles, []);
");
}
