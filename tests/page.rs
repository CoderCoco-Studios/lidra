//! Screens drawn as a page in a real browser: docs/intent/page.

mod common;
#[path = "page/driven.rs"]
mod driven;
use common::*;
use driven::*;
use std::fs;
use std::path::PathBuf;

/// A counter with some of each first element. What follows it is `Below`.
const COUNTER: &str = "app Try \"Try something.\"
  rule less \"The count stays low.\"
  state count: Int = 0
  state notes: List<Text> = []

error Full \"There is no more room.\"

action more(by: Int) fails Full {
  if count + by > 9 { fail Full }
  count += by
}

action note(words: Text) { notes = notes.add(words) }

action clear() { notes = [] }

view Front(app_now: Try) {
  Page(title: \"Counter\") {
    Readout(label: \"Count\", words: \"{app_now.count}\")
    Button(label: \"More\", press: more(1))
    Button(label: \"Lots\", press: more(100))
    for at, words in app_now.notes keyed at { Words(words) }
    Below(app_now)
  }
}

";
const MAIN: &str = "\nfn main(screen: system.Screen) { screen.run(Front) }\n";
const DRAFT: &str = "view Below(app_now: Try) {
  Toggle(label: \"Even\", on: app_now.count.remainder(2) == 0, press: more(1))
  Button(label: \"Clear\", press: clear())
  Drafter(send: note)
}

view Drafter(send: fn(Text) -> Action) {
  state draft: Text = \"\"
  action typed(letters: Text) { draft = letters }
  action submit() -> Action {
    const sent = send(draft)
    draft = \"\"
    sent
  }
  Row(gap: Small) {
    Field(label: \"Note\", text: draft, change: Some(typed), enter: Some(submit()))
    Button(label: \"Add\", press: submit())
    Words(\"Draft {draft}\")
  }
}
";

fn counter(below: &str) -> String {
    format!("{COUNTER}{below}{MAIN}").replace("remainder(2) == 0", "bit_and(1) == 0")
}

// Showing a program

// @spec PAGE-001, PAGE-002, PAGE-003, VIEW-056, LAYER-010
#[test]
fn a_program_shows_itself_and_ends_with_its_page() {
    let clock = "view Below(_: Try) { Words(\"Going\") }

fn main(screen: system.Screen, clock: system.Clock, terminal: system.Terminal) {
  screen.run(
    Front,
    jobs: fn(_) { [1] },
    work: fn(_, tell) {
      while true {
        clock.wait(50.milliseconds)
        tell(note(\"tick\"))
      }
      clear()
    },
  )
  terminal.print(\"Good night.\")
}
";
    driven(&format!("{COUNTER}{clock}"), "
  const address = await app.address;
  assert.match(app.out, /^Showing Try at http:\\/\\/127\\.0\\.0\\.1:\\d+\\/#[\\w-]{20,}\\n$/);
  assert.equal(await until(() => fs.readFileSync(folder + '/opened.txt', 'utf8')), address);
  const page = await open();
  await page.press('More');
  await page.shows('Counter', 'Count: 1', 'tick');
  await page.reload();
  await page.shows('Count: 1', 'tick');
  await page.press('More');
  await page.shows('Count: 2');
  assert.deepEqual(page.troubles, []);
  await page.close();
  const from = Date.now();
  await wait(5000);
  assert.equal(app.code, undefined);
  assert.equal(await app.ended, 0);
  assert.ok(Date.now() - from > 9000 && Date.now() - from < 13000, `${Date.now() - from}`);
  assert.match(app.out, /Good night\\.\\n$/);
");
}

// @spec PAGE-001, PAGE-004
#[test]
fn a_page_says_when_its_program_has_ended() {
    driven(&counter(DRAFT), "
  const page = await open();
  await page.press('More');
  await page.shows('Count: 1');
  app.child.kill('SIGINT');
  await until(() => page.evaluate(() => /has ended/.test(document.body.innerText)));
  assert.ok(await page.evaluate(() => [...document.querySelectorAll('[data-kind]')].every((node) => node.closest('[inert]'))));
");
    let bug = "view Below(_: Try) keeps less { Words(broken(0)) }\n\nfn broken(n: Int) -> Text\n  keeps less\n{\n  if n == 0 { bug \"zero <b>bad</b>\" }\n  \"fine\"\n}\n";
    driven(&counter(bug), "
  const page = await open();
  const words = await page.evaluate(() => document.body.innerText);
  assert.match(words, /zero <b>bad<\\/b>/);
  assert.match(words, /The count stays low\\./);
  assert.equal(await app.ended, 101);
  assert.match(app.err, /zero <b>bad/);
");
}

// @spec PAGE-021
#[test]
fn the_page_shows_what_a_mock_screen_reads() {
    let folders = ["examples", "docs/programs"].map(|name| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(name));
    let p = |keys: &str| (keys.split(' ').map(|key| format!("Press(\"{key}\")")).collect::<Vec<_>>().join(", "), keys.split(' ').map(|key| format!("await page.press('{key}');")).collect::<String>());
    let press = |labels: &[&str]| (labels.iter().map(|key| format!("Press(\"{key}\")")).collect::<Vec<_>>().join(", "), labels.iter().map(|key| format!("await page.press('{key}');")).collect::<String>());
    let own = |steps: &str, does: &str| (steps.to_string(), does.to_string());
    let samples = [
        ("calculator_screen", vec![p("2 + 3 × 4 ="), p("8 ÷ 0 ="), p("1 ÷ 3 =")]),
        ("rainfall", vec![press(&["March: 80 mm"])]),
        ("plans", vec![press(&["Solo, 5 a month"])]),
        ("film", vec![own("Tell(label: \"Rain\", event: Failed(\"it could not be fetched, or is of a kind that cannot be played here\"))", "")]),
        ("headlines", vec![own("", "")]),
        ("catch", vec![own("", "")]),
        ("pinboard", vec![own("Type(into: \"New note\", text: \"Call Sam\"), Press(\"Pin\")", "await page.getByLabel('New note').fill('Call Sam'); await page.press('Pin');")]),
        ("todo_screen", vec![press(&["Add"]), own(
            "Type(into: \"New task\", text: \"Milk\"), Press(\"Add\"), Type(into: \"New task\", text: \"Eggs\"), Enter(\"New task\"), Press(\"Remove task 1\"), Type(into: \"Task 2\", text: \"Six eggs\"), Enter(\"Task 2\")",
            "const box = page.getByLabel('New task'); await box.fill('Milk'); await page.press('Add'); await page.shows('New task:', 'Task 1: Milk'); await box.fill('Eggs'); await box.press('Enter'); await page.shows('Task 2: Eggs'); await page.press('Remove task 1'); await page.getByLabel('Task 2', {exact: true}).fill('Six eggs'); await page.getByLabel('Task 2', {exact: true}).press('Enter');",
        )]),
    ];
    std::thread::scope(|scope| {
        for (name, runs) in samples {
            let from = &folders;
            scope.spawn(move || {
                for (steps, does) in runs {
                    let here = Folder::new();
                    from.iter().for_each(|from| copy(from, &here.0));
                    let file = format!("{name}.lid");
                    for inside in ["fonts", "art"] {
                        fs::create_dir(here.0.join(inside)).unwrap();
                    }
                    for (of, to) in [("block.ttf", "fonts/Brand.ttf"), ("red.png", "art/badge.png"), ("words.vtt", "rain.vtt")] {
                        fs::write(here.0.join(to), sample(of)).unwrap();
                    }
                    let code = fs::read_to_string(here.0.join(&file)).unwrap();
                    driven_in(&here, name, &format!("const page = await open(); {does} await wait({}); fs.writeFileSync(folder + '/read.json', JSON.stringify(await page.read())); assert.deepEqual(page.troubles, []);", if name == "catch" { 0 } else { 400 }));
                    let read = fs::read_to_string(here.0.join("read.json")).unwrap().replace('{', "\\{").replace("no machine has that name", "nothing answers there");
                    here.write(&file, format!("{code}\ntest doing [{steps}] shows {read}\ntest read_whole {{ {read}.count > 2 }}\n").replace("test read_whole", "test"));
                    let ran = here.lidra(&["test", &file]);
                    assert_eq!(ran.code, 0, "{name}: {}{}", ran.out, ran.err);
                }
            });
        }
    });
}

/// Copies what the sample programs pack beside them.
fn copy(from: &std::path::Path, to: &std::path::Path) {
    for entry in fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap();
        if path.is_dir() && name != ".lidra" {
            fs::create_dir(to.join(name)).unwrap();
            copy(&path, &to.join(name));
        } else if path.is_file() {
            fs::copy(&path, to.join(name)).unwrap();
        }
    }
}

// What crosses

// @spec PAGE-010, PAGE-011, PAGE-012, LAYER-001, LAYER-002, LAYER-003
#[test]
fn only_what_changed_crosses_and_all_at_once() {
    driven(&counter(DRAFT), "
  const page = await open();
  await page.shows('Count: 0', 'Even: on');
  const kinds = (message) => message.map((one) => typeof one === 'string' ? one : Object.keys(one)[0]);
  await wait(100);
  page.messages.length = 0;
  await page.press('More');
  await page.shows('Count: 1', 'Even: off');
  assert.deepEqual(page.messages.map(kinds), [['Change', 'Change', 'Count']]);
  await page.press('Lots');
  await page.shows('There is no more room.');
  assert.deepEqual(page.messages.slice(1).map(kinds), [['Say', 'Count']]);
  await page.getByLabel('Note').fill('a');
  await page.press('Add');
  await page.shows('a');
  await page.getByLabel('Note').fill('b');
  await page.press('Add');
  await page.shows('a', 'b');
  page.messages.length = 0;
  await page.press('Clear');
  await until(async () => !(await page.read()).includes('b'));
  assert.deepEqual(kinds(page.messages[0]).filter((kind) => kind !== 'Move'), ['Gone', 'Gone', 'Count']);
  await page.close();
  await wait(200);

  const line = await raw(await app.address);
  line.say({ count: 0, what: { Hello: { address: '' } } });
  await until(() => line.heard);
  const first = JSON.parse(line.heard);
  const more = first.find((one) => one.Add && JSON.stringify(one).includes('\"More\"')).Add.element;
  line.heard = '';
  line.say({ count: 1, what: { Pressed: { element: 9999 } } });
  line.say('nonsense');
  line.say({ count: 2, what: { Changed: { element: more, text: 'x' } } });
  line.say({ count: 3, what: { Pressed: { element: more } } });
  await until(() => line.heard.includes('\"count\":3'));
  assert.ok(!line.heard.split('\\n').slice(0, 2).join().includes('Change'), line.heard);
  assert.match(line.heard, /\"2\"/);
");
}

// @spec PAGE-013, LAYER-011
#[test]
fn fast_typing_never_jumps_back() {
    let slow = DRAFT.replace("{ draft = letters }", "{ draft = slowly(letters) }").replace("  Row(gap: Small) {\n", "  Row(gap: Small) {\n") + "
fn slowly(letters: Text) -> Text {
  var sum = 1
  for n in 1 to 9000000 { sum = sum.bit_xor(n * 7) }
  if sum == 0 { \"\" } else { letters.uppercase() }
}
";
    driven(&counter(&slow), "
  const page = await open();
  const box = page.getByLabel('Note');
  await box.focus();
  const seen = [];
  const words = 'the quick brown fox jumps';
  for (const letter of words) {
    await page.keyboard.type(letter);
    seen.push(await box.inputValue());
  }
  for (let at = 1; at < seen.length; at++) assert.equal(seen[at].length, at + 1, seen.join('|'));
  await page.shows('Draft ' + words.toUpperCase(), 'Note: ' + words.toUpperCase());
  await box.press('Enter');
  await page.shows('Note:', words.toUpperCase());
");
}

// Drawing

// @spec PAGE-020, LAYER-012
#[test]
fn every_element_is_the_browsers_own_and_has_a_name() {
    driven(&counter(DRAFT), "
  const page = await open();
  for (const [role, name] of [['heading', 'Counter'], ['button', 'More'], ['switch', 'Even'], ['textbox', 'Note'], ['main', null]])
    assert.equal(await page.getByRole(role, name ? { name, exact: true } : {}).count(), 1, role);
  assert.equal(await page.title(), 'Counter');
  assert.equal(await page.getByRole('switch', { checked: true }).count(), 1);
  await page.getByRole('button', { name: 'Lots' }).focus();
  await page.keyboard.press('Enter');
  await until(() => page.getByRole('alert').filter({ hasText: 'There is no more room.' }).count());
  await page.keyboard.press('Shift+Tab');
  await page.keyboard.press('Space');
  await page.shows('Count: 1');
  assert.ok(!(await page.read()).includes('There is no more room.'));
  const small = await page.evaluate(() => [...document.querySelectorAll('button, input')].map((node) => (node.closest('label') || node).getBoundingClientRect()).filter((box) => box.width < 44 || box.height < 44).length);
  assert.equal(small, 0);
");
}

// Kept to this person

// @spec PAGE-030, PAGE-031
#[test]
fn nobody_else_reaches_the_page() {
    driven(&counter(DRAFT), "
  const address = await app.address, to = new URL(address);
  const refused = async (how) => {
    const line = await raw(address, how);
    line.say({ count: 0, what: { Hello: { address: '' } } });
    await until(() => !line.open, JSON.stringify(how));
    assert.equal(line.heard, '', JSON.stringify(how));
  };
  await refused({ key: 'wrong' });
  await refused({ key: 'x'.repeat(to.hash.length - 1) });
  await refused({ host: 'evil.example:' + to.port });
  await refused({ origin: 'http://evil.example' });
  await refused({ origin: 'null' });
  await refused({ origin: null });
  const get = (path, headers) => new Promise((go) => require('http').get({ port: to.port, host: '127.0.0.1', path, headers }, (answer) => { answer.resume(); go(answer); }));
  assert.equal((await get('/', {})).statusCode, 200);
  assert.equal((await get('/', { Host: 'evil.example' })).statusCode, 403);
  assert.equal((await get('/file/0.png', {})).statusCode, 403);
  assert.equal((await get('/other', {})).statusCode, 404);
  const page = await open();
  await page.press('More');
  await page.shows('Count: 1');
  const second = await open();
  const words = await second.evaluate(() => document.body.innerText);
  assert.match(words, /already open/);
  assert.ok(!words.includes('Counter'));
  await page.press('More');
  await page.shows('Count: 2');
".replace("require('http')", "process.getBuiltinModule('http')").as_str());
}

// @spec PAGE-032, PAGE-033
#[test]
fn text_is_only_ever_text() {
    driven(&counter(DRAFT), "
  const page = await open();
  const bad = '<img src=x onerror=alert(1)> \\u2028\"\\'\\\\ </script> 🌧';
  await page.getByLabel('Note').fill(bad);
  await page.press('Add');
  await page.shows(bad.trim());
  assert.equal(await page.evaluate(() => document.querySelectorAll('img, script:not([src])').length), 0);
  const policy = await page.evaluate(() => fetch(location.origin + '/').then((it) => it.headers.get('content-security-policy')));
  assert.match(policy, /default-src 'none'/);
  assert.match(policy, /script-src 'self'(;|$)/);
  assert.match(policy, /img-src 'self'(;|$)/);
  const ran = await page.evaluate(() => { const it = document.createElement('script'); it.textContent = 'window.bad = 1'; document.body.append(it); return window.bad; });
  assert.equal(ran, undefined);
");
}

// Every action, written down

// @spec VIEW-058
#[test]
fn each_action_that_worked_is_recorded() {
    let main = "
fn main(screen: system.Screen, terminal: system.Terminal) {
  screen.run(
    Front,
    record: fn(did) {
      const values = Json.write(did.values)
      terminal.print(\"{did.name} {values} {did.place}\")
    },
  )
}
";
    driven(&format!("{COUNTER}{DRAFT}{main}").replace("remainder(2) == 0", "bit_and(1) == 0"), r#"
  const page = await open();
  await page.press('More');
  await page.press('Lots');
  await page.shows('Count: 1', 'There is no more room.');
  await page.getByLabel('Note').fill('a "b"');
  await page.shows('Draft a "b"');
  await page.press('Add');
  await page.shows('a "b"', 'Draft');
  const lines = app.out.split('\n').slice(1, -1), place = lines[1].split(' ').at(-1);
  assert.ok(place.length > 1);
  const words = JSON.stringify('a "b"');
  assert.deepEqual(lines, ['more {"by":1} ', `typed {"letters":${words}} ${place}`, `submit {} ${place}`, `note {"words":${words}} `]);
"#);
}
