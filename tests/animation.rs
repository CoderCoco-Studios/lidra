//! The package that plays Lottie files: packages/animation.

mod common;
#[path = "page/driven.rs"]
mod driven;
use common::*;
use driven::*;
use std::{fs, path::Path};

/// A square that goes from the left to the right in half a second.
const SLIDE: &str = r#"{"v":"5.7.0","fr":30,"ip":0,"op":16,"w":200,"h":100,"nm":"slide","ddd":0,"assets":[],"layers":[{"ddd":0,"ind":1,"ty":4,"nm":"square","sr":1,"ks":{"o":{"a":0,"k":100},"r":{"a":0,"k":0},"p":{"a":1,"k":[{"t":0,"s":[20,50,0],"i":{"x":1,"y":1},"o":{"x":0,"y":0}},{"t":15,"s":[180,50,0]}]},"a":{"a":0,"k":[0,0,0]},"s":{"a":0,"k":[100,100,100]}},"ao":0,"shapes":[{"ty":"gr","it":[{"ty":"rc","d":1,"s":{"a":0,"k":[40,40]},"p":{"a":0,"k":[0,0]},"r":{"a":0,"k":4}},{"ty":"fl","c":{"a":0,"k":[0.2,0.4,0.9,1]},"o":{"a":0,"k":100},"r":1},{"ty":"tr","p":{"a":0,"k":[0,0]},"a":{"a":0,"k":[0,0]},"s":{"a":0,"k":[100,100]},"r":{"a":0,"k":0},"o":{"a":0,"k":100}}]}],"ip":0,"op":16,"st":0,"bm":0}]}"#;

fn sliding(again: bool, slide: impl AsRef<[u8]>) -> Folder {
    let folder = Folder::with("try.lid", format!("goal Try \"Try something.\"

app Try for Try
  state plays: Bool = true
  state count: Int = 0

import Animation from lidra \"codercoco-studios/animation\" for Try
import slide from file \"slide.lottie\"

action turn() {{ plays = not plays }}
action more() {{ count += 1 }}

view Front(app_now: Try) {{
  Page(title: \"Slides\") {{
    Animation(label: \"A square\", file: slide.bytes, playing: app_now.plays, again: {again}, look: [Width(200), Height(100)])
    Button(label: \"Turn\", press: turn())
    Button(label: \"More\", press: more())
    Words(\"{{app_now.count}}\")
  }}
}}

fn main(screen: Screen) {{ screen.run(Front) }}

test Front(Try()).read() == [\"Slides\", \"A square\", \"Turn\", \"More\", \"0\"]
"));
    fs::write(folder.0.join("slide.lottie"), slide).unwrap();
    folder.write("packages.lid", "packages for Try\n  lidra \"codercoco-studios/animation\" 1.0.0 from \"animation\"\n");
    fs::create_dir(folder.0.join("animation")).unwrap();
    for name in ["animation.lid", "animation.js", "packages.lid"] {
        fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("packages/animation").join(name), folder.0.join("animation").join(name)).unwrap();
    }
    folder
}

/// Where the square is, from 20 to 180.
const WHERE: &str = "
  const at = async () => {
    const square = page.frameLocator('iframe').locator('svg g[transform]').first();
    return Number(/matrix\\(1,0,0,1,([\\d.]+)/.exec(await square.getAttribute('transform'))[1]);
  };
";

// @spec BRING-050
#[test]
fn a_program_needs_only_its_label_and_file() {
    let ran = sliding(true, SLIDE).lidra(&["test", "try.lid"]);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
}

// @spec BRING-051
#[test]
fn it_plays_again_and_again_until_told_to_stop() {
    driven_in(&sliding(true, SLIDE), "try", &format!("
  const page = await open();{WHERE}{}", "
  const all = [];
  for (let time = 0; time < 40; time++) (all.push(await at()), await wait(40));
  const back = all.filter((place, index) => index && place < all[index - 1]).length;
  assert.ok(back >= 2, `it went back ${back} times: ${all}`);
  await page.press('Turn');
  await wait(100);
  const stopped = await at();
  await wait(200);
  assert.equal(await at(), stopped);
  // Another change of the program does not start it.
  await page.press('More');
  await page.shows('1');
  assert.equal(await at(), stopped);
  await page.press('Turn');
  await until(async () => await at() !== stopped, 'it going on');
  assert.deepEqual(page.troubles, []);
"));
}

// @spec BRING-051
#[test]
fn it_plays_once_and_anew_when_told() {
    driven_in(&sliding(false, SLIDE), "try", &format!("
  const page = await open();{WHERE}{}", "
  await until(async () => await at() > 170, 'the end');
  await wait(300);
  const end = await at();
  assert.ok(end > 170, `it is at ${end}`);
  await page.press('Turn');
  await page.press('Turn');
  await until(async () => await at() < 150, 'it beginning anew');
  await until(async () => await at() === end, 'the end again');
"));
}

// @spec BRING-052
#[test]
fn its_last_picture_stands_still_with_less_motion() {
    driven_in(&sliding(true, SLIDE), "try", &format!("
  const page = await open(undefined, {{ reducedMotion: 'reduce' }});{WHERE}{}", "
  for (let time = 0; time < 8; time++) {
    assert.ok(await at() > 170, `it is at ${await at()}`);
    await wait(50);
  }
"));
}

// @spec BRING-053
#[test]
fn another_file_is_named() {
    driven_in(&sliding(true, "{\"name\": \"no animation\"}"), "try", "
  const page = await open();
  await until(() => page.evaluate(() => document.body.innerText.includes('this file is not a Lottie animation')), 'the reason');
  assert.ok(await page.evaluate(() => document.body.innerText.includes('A square')));
");
}

/// A zip of files that are not made smaller.
fn zip(files: &[(&str, &[u8])]) -> Vec<u8> {
    let sum = |bytes: &[u8]| !bytes.iter().fold(!0u32, |sum, byte| (0..8).fold(sum ^ u32::from(*byte), |sum, _| sum >> 1 ^ (0xedb8_8320 & (sum & 1).wrapping_neg())));
    let (mut all, mut list) = (Vec::new(), Vec::new());
    for (name, bytes) in files {
        let mut about = vec![20, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        for number in [sum(bytes), bytes.len() as u32, bytes.len() as u32, name.len() as u32] {
            about.extend(number.to_le_bytes());
        }
        list.extend([b"PK\x01\x02\x14\0", &about[..], &[0; 10], &(all.len() as u32).to_le_bytes(), name.as_bytes()].concat());
        all.extend([b"PK\x03\x04", &about[..], name.as_bytes(), bytes].concat());
    }
    let (count, start) = ((files.len() as u16).to_le_bytes(), (all.len() as u32).to_le_bytes());
    let size = (list.len() as u32).to_le_bytes();
    [&all[..], &list, b"PK\x05\x06\0\0\0\0", &count, &count, &size, &start, &[0; 2]].concat()
}

// @spec BRING-050
#[test]
fn a_file_with_its_pictures_in_a_zip_plays() {
    let badge = r#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><rect width="40" height="40"/></svg>"#;
    let slide = SLIDE.replace(r#""assets":[]"#, r#""assets":[{"id":"badge","w":40,"h":40,"u":"","p":"badge.svg","e":0}]"#).replace(r#""layers":["#, r#""layers":[{"ddd":0,"ind":2,"ty":2,"nm":"badge","refId":"badge","sr":1,"ks":{"o":{"a":0,"k":100},"r":{"a":0,"k":0},"p":{"a":0,"k":[0,0,0]},"a":{"a":0,"k":[0,0,0]},"s":{"a":0,"k":[100,100,100]}},"ip":0,"op":16,"st":0,"bm":0},"#);
    let file = zip(&[("manifest.json", br#"{"version":"2","animations":[{"id":"slide"}]}"#), ("a/slide.json", slide.as_bytes()), ("i/badge.svg", badge.as_bytes())]);
    driven_in(&sliding(true, file), "try", "
  const page = await open();
  const picture = page.frameLocator('iframe').locator('svg > g image');
  await until(async () => await picture.count() === 1, 'the picture');
  assert.ok((await picture.evaluate((it) => it.href.baseVal)).startsWith('data:image/svg+xml;base64,'));
  assert.deepEqual(page.troubles, []);
");
}
