//! Film, sound, files, the clipboard, keys and addresses in a real browser:
//! docs/intent/media and docs/intent/layers.

mod common;
#[path = "page/driven.rs"]
mod driven;
use common::*;
use driven::*;

// @spec MEDIA-020, MEDIA-021, MEDIA-022, MEDIA-023, MEDIA-024, MEDIA-025, MEDIA-026, MEDIA-027, MEDIA-028, MEDIA-029, MEDIA-031, PAGE-032
#[test]
fn film_and_sound_play() {
    let folder = Folder::with(
        "try.lid",
        "goal Try \"Try something.\"

app Try for Try
  state playing: Bool = false
  state place: Duration = 0.seconds
  state shown: Bool = true
  state rings: Int = 0
  state log: List<Text> = []

import film from file \"film.webm\"
import beep from file \"beep.wav\"
import words from file \"words.vtt\"

action play(now: Bool) { playing = now }

action jump() { place = 2.seconds }

action hide() { shown = false }

action ring() { rings += 1 }

action noted(what: Text) { log = log.add(what) }

action heard(event: Played) {
  match event {
    Ready(length) => {
      const long = length else 0.seconds
      log = log.add(\"ready {long.in_seconds().round(0)}\")
    }
    Started => {
      playing = true
      log = log.add(\"started\")
    }
    Stopped => {
      playing = false
      log = log.add(\"stopped\")
    }
    Reached(at) => { place = at }
    Waiting => {}
    Ended => {
      playing = false
      log = log.add(\"ended\")
    }
    Failed(why) => { log = log.add(\"failed {why}\") }
  }
}

fn words_of(event: Played) -> Text {
  match event {
    Started => \"on\"
    Ended => \"end\"
    Failed(_) => \"failed\"
    _ => \"other\"
  }
}

view Front(app_now: Try) {
  Page(title: \"Film\") {
    if app_now.shown {
      Video(
        label: \"Blue\",
        from: Packed(film),
        playing: app_now.playing,
        at: app_now.place,
        volume: 0.5,
        captions: Some(Captions(from: Packed(words), language: \"en\")),
        tell: fn(event) { heard(event) },
        look: [Width(320), Height(180)],
      )
    }
    Video(
      label: \"Far\",
      from: At(\"http://127.0.0.1:9/far.webm\"),
      playing: false,
      at: 0.seconds,
      volume: 1,
      captions: None,
      tell: fn(event) { noted(\"far {words_of(event)}\") },
    )
    for at in 1 to app_now.rings keyed at {
      Sound(from: Packed(beep), playing: true, tell: Some(fn(event) { noted(\"beep {words_of(event)}\") }))
    }
    Button(label: \"Play\", press: play(true))
    Button(label: \"Pause\", press: play(false))
    Button(label: \"Jump\", press: jump())
    Button(label: \"Hide\", press: hide())
    Button(label: \"Ring\", press: ring())
    Words(\"at {app_now.place.in_seconds().round(0)}\")
    Words(\"log {app_now.log.join(\", \")}\")
  }
}

fn main(screen: Screen) { screen.run(Front) }
"
        .replace("app_now.log.join(\", \")", "all(app_now.log)")
        .replace("view Front", "fn all(log: List<Text>) -> Text { log.join(\", \") }\n\nview Front"),
    );
    for name in ["film.webm", "beep.wav", "words.vtt"] {
        folder.write(name, sample(name));
    }
    driven_in(&folder, "try", "
  const page = await open();
  const far = [];
  page.on('request', (one) => far.push(one.url()));
  const log = async () => (await page.read()).find((line) => line.startsWith('log')).slice(4);
  const logs = (words) => until(async () => (await log()).includes(words), words).catch(async (why) => { throw new Error(`${why.message}: ${await log()}`); });
  const film = (ask) => page.evaluate(ask, undefined);
  await logs('ready 3');
  await logs('far failed');
  assert.ok(!far.some((url) => url.includes('far.webm')));
  assert.equal(await film(() => document.querySelector('video').paused), true);
  assert.equal(await film(() => document.querySelector('video').volume), 0.5);
  assert.equal(await film(() => document.querySelector('video').controls), false);

  // Refused, as browsers do before the person has touched the page, and the program
  // hears of it. What drives this test counts as a touch, so the refusal is made here.
  await film(() => { document.querySelector('video').play = () => Promise.reject(new DOMException('no', 'NotAllowedError')); });
  await page.press('Play');
  await logs('stopped');
  await page.shows('Blue: stopped');
  await film(() => { delete document.querySelector('video').play; });

  // It plays, tells where it is a few times a second, and is not moved by its own reports.
  await page.getByRole('button', { name: 'Play' }).click();
  await logs('started');
  await page.shows('Blue: playing');
  const count = () => page.sent.filter((one) => one.Heard && kindOf(one.Heard.event).startsWith('Reached')).length;
  function kindOf(event) { return typeof event === 'string' ? event : Object.keys(event)[0]; }
  await film(() => { window.seeks = 0; document.querySelector('video').addEventListener('seeking', () => window.seeks++); });
  const before = count();
  await wait(1000);
  const often = count() - before;
  assert.ok(often >= 2 && often <= 10, `${often} times`);
  assert.equal(await film(() => window.seeks), 0);
  assert.deepEqual(await film(() => [...document.querySelector('video').textTracks].map((track) => [track.mode, track.activeCues && track.activeCues.length && track.activeCues[0].text])), [['showing', 'Blue all over']]);

  // Moved and stopped by the program, and by the system.
  // Slowly, or a busy machine would reach the end of so short a film first.
  await film(() => { document.querySelector('video').playbackRate = 0.1; });
  // The film says where it is before the program has heard of the press.
  await film(() => {
    [...document.querySelectorAll('button')].find((one) => one.textContent === 'Jump').click();
    document.querySelector('video').onseeked();
  });
  await until(async () => await film(() => window.seeks === 1 && document.querySelector('video').currentTime >= 2), 'the jump');
  await page.press('Pause');
  await until(() => film(() => document.querySelector('video').paused));
  await page.press('Play');
  await until(() => film(() => !document.querySelector('video').paused));
  await film(() => document.querySelector('video').pause());
  await until(async () => (await log()).endsWith('stopped'), 'the system stopping it');
  await page.shows('Blue: stopped');
  await film(() => { document.querySelector('video').playbackRate = 1; });
  await page.press('Play');
  await logs('ended');

  // A sound plays once each time one appears.
  await page.press('Ring');
  await logs('beep end');
  await page.press('Ring');
  await until(async () => (await log()).split('beep end').length === 3, 'the second');
  assert.equal((await log()).split('beep on').length, 3);

  // What is no longer shown is no longer heard.
  await film(() => { window.film = document.querySelector('video'); });
  await page.press('Play');
  await until(() => film(() => !window.film.paused));
  await page.press('Hide');
  await until(() => film(() => window.film.paused && !window.film.isConnected));
  assert.deepEqual(page.troubles, []);
");
}

const DESK: &str = "goal Try \"Try something.\"

app Try for Try
  state said: List<Text> = []
  state deep: Bool = false

action take(files: List<Given>) {
  for file in files { said = said.add(\"{file.name} {file.kind} {file.bytes.count}\") }
}

action copied() { said = said.add(\"copied\") }

action undo() { said = said.add(\"undone\") }

action go(on: Bool) { deep = on }

action lead(address: Text) {
  said = said.add(\"led to {address}\")
  deep = address == \"/deep\"
}

view Front(app_now: Try) {
  if app_now.deep {
    Page(title: \"Deep\", back: Some(go(false)), address: Some(\"/deep\")) { Said(app_now) }
  } else {
    Page(title: \"Desk\", address: Some(\"/\")) {
      Landing(label: \"Files\", given: Some(fn(files) { take(files) }), look: [Width(300), Height(100)]) { Words(\"Drop here\") }
      Picker(label: \"Choose\", given: fn(files) { take(files) })
      Button(label: \"Copy\", press: copied(), copies: Some(\"<b>words</b>\"))
      Shortcut(label: \"Undo\", keys: [CommandKey, Character(\"z\")], press: undo())
      Button(label: \"Go\", press: go(true))
      Said(app_now)
    }
  }
}

view Said(app_now: Try) {
  for at, words in app_now.said keyed at { Words(words) }
}

fn main(screen: Screen) { screen.run(Front, opened: fn(address) { lead(address) }) }
";

// @spec LAYER-014, LAYER-015, LAYER-017, LAYER-018, LAYER-019
#[test]
fn files_keys_and_addresses_reach_the_program() {
    driven(DESK, "
  const page = await open(undefined, { permissions: ['clipboard-read', 'clipboard-write'] });
  // Dropped, pasted and picked.
  const give = (kind) => page.evaluate((kind) => {
    const data = new DataTransfer();
    data.items.add(new File([new Uint8Array([0, 255, 7])], `${kind}.bin`, { type: 'image/png' }));
    const node = document.querySelector('.k-Landing');
    if (kind === 'paste') return void node.dispatchEvent(new ClipboardEvent('paste', { clipboardData: data, bubbles: true, cancelable: true }));
    for (const name of ['dragenter', 'dragover', 'drop']) node.dispatchEvent(new DragEvent(name, { dataTransfer: data, bubbles: true, cancelable: true }));
  }, kind);
  await give('drop');
  await page.shows('drop.bin image/png 3');
  await give('paste');
  await page.shows('paste.bin image/png 3');
  const [chooser] = await Promise.all([page.waitForEvent('filechooser'), page.getByRole('button', { name: 'Choose' }).click()]);
  await chooser.setFiles([{ name: 'one.txt', mimeType: 'text/plain', buffer: Buffer.from('hello') }, { name: 'big.txt', mimeType: 'text/plain', buffer: Buffer.alloc(3000000, 'a') }]);
  await page.shows('one.txt text/plain 5', 'big.txt text/plain 3000000');

  await page.getByRole('button', { name: 'Copy' }).click();
  await page.shows('copied');
  assert.equal(await page.evaluate(() => navigator.clipboard.readText()), '<b>words</b>');

  await page.keyboard.press('z');
  await page.keyboard.press('Control+z');
  await page.shows('undone');
  assert.equal((await page.read()).filter((line) => line === 'undone').length, 1);

  // The page's own address follows the program, and the browser's back leads back.
  const at = () => page.evaluate(() => location.hash.replace(/^#[^/]*/, ''));
  assert.equal(await at(), '/');
  await page.press('Go');
  await page.shows('Deep');
  await until(async () => await at() === '/deep', 'the address');
  await page.goBack();
  await page.shows('Desk');
  await until(async () => await at() === '/', 'the first address');
  await page.evaluate(() => { location.hash = location.hash.replace(/\\/.*$/, '/deep'); });
  await page.shows('Deep', 'led to /deep');
  assert.deepEqual(page.troubles, []);
  await page.close();

  const second = await open(`${await app.address}/deep`);
  await second.shows('Deep');
  assert.equal((await second.read()).filter((line) => line === 'led to /deep').length, 2);
");
}
