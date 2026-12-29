//! Views that a file in JavaScript draws, as a real browser shows them: docs/intent/brought.

mod common;
#[path = "page/driven.rs"]
mod driven;
use common::*;
use driven::*;

fn program(devices: &str) -> String {
    format!("goal Try \"Try something.\"

app Try for Try
  state heard: List<Text> = []
  state count: Int = 1
  state shown: Bool = true

type Seen = Shown(what: Text) | Took(picture: Bytes, places: List<Float32>)

import view Eye(label: Text, count: Int, whole: Bytes, points: List<Float32>, tell: fn(Seen) -> Action) from file \"eye.js\" for Try
{devices}
action hears(seen: Seen) {{
  heard = heard.add(match seen {{
    Shown(what) => what
    Took(picture, places) => \"took {{picture.count}} {{places.sum()}}\"
  }})
}}

action more() {{ count += 1 }}

action show() {{ shown = not shown }}

view Front(app_now: Try) {{
  Button(label: \"More\", press: more())
  Button(label: \"Show\", press: show())
  if app_now.shown {{
    Eye(label: \"Eye {{app_now.count}}\", count: app_now.count, whole: \"abc\".bytes, points: [1.0, 2.5], tell: fn(seen) {{ hears(seen) }}, look: [Height(90)])
  }}
  for line in app_now.heard keyed line {{ Words(line) }}
}}

fn main(screen: Screen) {{ screen.run(Front) }}
")
}

fn shown(devices: &str, js: &str, script: &str) {
    let folder = Folder::with("try.lid", program(devices));
    folder.write("eye.js", js);
    folder.write("part.js", "export const said = (what) => ({ Shown: { what } });\n");
    driven_in(&folder, "try", script);
}

// @spec BRING-004, BRING-020, BRING-023, BRING-024, BRING-026
#[test]
fn it_draws_what_it_is_given_and_answers() {
    shown("", "
import { said } from './part.js';
export function view(place) {
  const words = document.createElement('p');
  place.node.append(words);
  let last;
  return {
    show(inputs) {
      const { count, whole, points, tell } = inputs;
      words.textContent = `${count} ${whole.constructor.name} ${whole} ${points.constructor.name} ${points} ${place.colors.paper} ${last === points}`;
      last = points;
      if (count === 2) tell({ Took: { picture: new Uint8Array(5), places: new Float32Array([0.5, 2]) } });
    },
    gone() { last && (globalThis.tells ??= 0); parentTold(); },
  };
  function parentTold() { document.title = 'gone'; }
}
", "
  const page = await open();
  await page.shows('Eye 1');
  const inside = () => page.frames()[1]?.evaluate(() => document.body.innerText.trim());
  await until(async () => /^1 Uint8Array 97,98,99 Float32Array 1,2.5 #[0-9a-f]{6} false$/.test(await inside()), 'what it is given');
  await page.press('More');
  await page.shows('Eye 2', 'took 5 2.5');
  // What did not change was not sent again.
  await until(async () => (await inside()).endsWith(' true'), 'the same list');
  const gave = page.messages.flat().filter((order) => order.Holds).map((order) => order.Holds.inputs.map((one) => Object.values(one)[0].name));
  assert.deepEqual(gave, [['label', 'count', 'whole', 'points'], ['label', 'count']]);
  assert.equal((await page.box('Show')).width > 0, true);
  assert.equal(await page.evaluate(() => document.querySelector('iframe').getBoundingClientRect().height), 90);
  await page.press('Show');
  await until(() => page.frames().length === 1, 'the frame going');
  await page.press('Show');
  await page.shows('Eye 2');
  await until(async () => (await inside())?.startsWith('2 '), 'it coming back');
  assert.deepEqual(page.troubles, []);
");
}

const TRIES: &str = "
export function view(place) {
  const came = {};
  const tries = async (name, act) => { came[name] = await Promise.resolve().then(act).then(() => 'yes', (why) => why.name); };
  const media = (what) => navigator.mediaDevices.getUserMedia(what);
  const all = Promise.all([
    tries('camera', () => media({ video: true })),
    tries('microphone', () => media({ audio: true })),
    tries('network', () => fetch(place.node.baseURI.replace('frame.html', 'page.js'))),
    tries('elsewhere', () => fetch('https://example.com/')),
    tries('page', () => parent.document.title),
    tries('kept', () => { localStorage.x = 1; }),
  ]);
  return { show: ({ tell }) => all.then(() => tell({ Shown: { what: Object.entries(came).sort().join(' ') } })) };
}
";

// @spec BRING-021
#[test]
fn a_frame_reaches_nothing_by_itself() {
    shown("", TRIES, "
  // needs a camera
  const page = await open(undefined, { permissions: ['camera', 'microphone'] });
  await page.shows('camera,SecurityError elsewhere,TypeError kept,SecurityError microphone,SecurityError network,TypeError page,SecurityError');
  // Nor can it leave for another address, and take what it was given along.
  await page.frames()[1].evaluate(() => { location.href = 'https://example.com/?all'; });
  await wait(300);
  assert.equal(page.frames().some((frame) => frame.url().includes('example.com')), false);
");
}

// @spec BRING-022
#[test]
fn a_frame_gets_the_devices_it_names() {
    shown("  device \"camera\" \"It looks.\"\n", TRIES, "
  // needs a camera
  const page = await open(undefined, { permissions: ['camera', 'microphone'] });
  await until(async () => (await page.read()).some((line) => line.startsWith('camera,yes elsewhere,TypeError')), 'the camera');
  assert.match((await page.read()).join(), /microphone,NotAllowedError network,TypeError/);
");
}

// @spec BRING-025
#[test]
fn what_goes_wrong_in_it_stays_there() {
    let words = "
  const page = await open();
  const inside = () => page.evaluate(() => document.querySelector('.k-Frame').innerText.trim());
";
    shown("", "export function view() { return { show({ count, tell }) { tell(count === 2 ? 7 : { Shown: { what: 'fine' } }); } }; }\n", &format!("{words}
  await page.shows('fine');
  await page.press('More');
  await until(async () => await inside() === 'Eye 2: tell was given what does not fit its type. the top: 7 is not one of Shown and Took', 'what was wrong');
  await page.press('More');
  await wait(50);
  assert.deepEqual(page.troubles, []);
"));
    shown("", "export function view() { return { show({ count }) { if (count === 2) throw new Error('no more ink'); } }; }\n", &format!("{words}
  await page.shows('Eye 1');
  await page.press('More');
  await until(async () => await inside() === 'Eye 2: no more ink', 'what was wrong');
  await page.press('Show');
  await until(() => page.evaluate(() => !document.querySelector('.k-Frame')), 'it going');
"));
}

// @spec BRING-026
#[test]
fn it_hears_that_it_goes() {
    shown("", "export function view() { let last; return { show(inputs) { last = inputs; }, gone() { last.tell({ Shown: { what: 'bye' } }); } }; }\n", "
  const page = await open();
  await until(() => page.frames().length === 2, 'the frame');
  await wait(200);
  await page.press('Show');
  await until(() => page.frames().length === 1, 'the frame going');
  assert.equal(page.sent.filter((what) => what.Called).length, 1);
  assert.deepEqual(page.troubles, []);
");
}

// @spec BRING-004
#[test]
fn one_that_nothing_shows_is_left_out() {
    let folder = Folder::with("try.lid", "goal Try \"Try something.\"\n\napp Try for Try\n  state on: Int = 0\n\nexport import view Eye(label: Text) from file \"eye.js\" for Try\n\nview Front(now: Try) { Words(\"on {now.on}\") }\n\nfn main(screen: Screen) { screen.run(Front) }\n");
    folder.write("eye.js", "export function view() { return { show() { console.log('a long tail of words'); } }; }\n");
    // The tool that joins JavaScript is fetched at most here.
    folder.lidra(&["check", "try.lid"]);
    let c = folder.written();
    assert!(!c.contains("a long tail"), "it was packed");
}
