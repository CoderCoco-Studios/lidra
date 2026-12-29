//! The package that shows a camera: packages/camera.

mod common;
#[path = "page/driven.rs"]
mod driven;
use common::*;
use driven::*;
use std::{fs, path::Path};

const ALLOWED: &str = "  device \"camera\" \"The picture goes beside the plan.\"\n";

/// A program with the package's folder beside it.
fn door(allows: &str, rest: &str) -> Folder {
    let steps = if rest.is_empty() { "" } else { ", starts, takes, fails_to_show" };
    let folder = Folder::with("try.lid", format!("goal Try \"Try something.\"

app Try for Try
  state shown: Bool = false
  state which: Which = BackCamera
  state log: List<Text> = []

import CameraView, Which, Seen{steps} from lidra \"codercoco-studios/camera\" for Try
{allows}
action show(now: Bool) {{ shown = now }}

action turn() {{ which = FrontCamera }}

action seen(what: Seen) {{
  log = log.add(match what {{
    Started => \"started\"
    Took(picture) => {{
      const first = picture[0] else 0
      const size = if picture.count > 1000 {{ \"large\" }} else {{ \"small\" }}
      \"picture {{first}} {{size}}\"
    }}
    Failed(why) => \"failed {{why}}\"
  }})
}}

view Front(app_now: Try) {{
  Page(title: \"Door\") {{
    if app_now.shown {{
      CameraView(label: \"Front door\", which: app_now.which, tell: fn(what) {{ seen(what) }}, look: [Width(320), Height(240)])
    }}
    Button(label: \"Show\", press: show(true))
    Button(label: \"Hide\", press: show(false))
    Button(label: \"Turn\", press: turn())
    for at, words in app_now.log keyed at {{ Words(words) }}
  }}
}}

fn main(screen: Screen) {{ screen.run(Front) }}
{rest}"));
    folder.write("packages.lid", "packages for Try\n  lidra \"codercoco-studios/camera\" 1.0.0 from \"camera\"\n");
    fs::create_dir(folder.0.join("camera")).unwrap();
    for name in ["camera.lid", "camera.js", "packages.lid"] {
        fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("packages/camera").join(name), folder.0.join("camera").join(name)).unwrap();
    }
    folder
}

// @spec BRING-045
#[test]
fn the_package_passes_its_own_tests() {
    let folder = door(ALLOWED, "");
    let ran = folder.lidra(&["test", "camera/camera.lid"]);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
}

// @spec BRING-011, BRING-040
#[test]
fn a_program_allows_the_camera() {
    let ran = door(ALLOWED, "").lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
    let ran = door("", "").lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 1, "{}", ran.out);
    assert!(ran.err.contains("codercoco-studios/camera brings CameraView, which may use the camera, so this import has to allow it\n"), "{}", ran.err);
    assert!(ran.err.contains("try: device \"camera\" \"It shows what the camera sees, and takes a picture at a press.\"\n"), "{}", ran.err);
    let ran = door("  device \"camera\" \"\"\n", "").lidra(&["check", "try.lid"]);
    assert!(ran.err.contains("this does not say why"), "{}", ran.err);
    let ran = door("  device \"microphone\" \"It listens.\"\n", "").lidra(&["check", "try.lid"]);
    assert!(ran.err.contains("which may use the camera, so"), "{}", ran.err);
}

// @spec BRING-045
#[test]
fn a_test_takes_a_picture_with_no_camera() {
    let folder = door(ALLOWED, "
test doing [Press(label: \"Show\")] shows [\"Front door\"]
test doing [Press(label: \"Show\"), starts(\"Front door\"), takes(label: \"Front door\", picture: \"four\".bytes)] shows [\"started\", \"picture 102 small\"]
test doing [Press(label: \"Show\"), fails_to_show(label: \"Front door\", why: \"no\")] shows [\"failed no\"]
");
    let ran = folder.lidra(&["test", "try.lid"]);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
}

/// Notes in every frame what it asks of the camera, before the frame does anything.
const NOTED: &str = "
  await page.addInitScript(() => {
    const top = window.top;
    top.wanted ??= [];
    const real = navigator.mediaDevices.getUserMedia.bind(navigator.mediaDevices);
    navigator.mediaDevices.getUserMedia = async (what) => {
      top.wanted.push(what.video.facingMode.ideal);
      if (top.slow) await new Promise((go) => (top.agree = go));
      return (top.stream = await real(what));
    };
    const drawn = HTMLCanvasElement.prototype.toBlob;
    HTMLCanvasElement.prototype.toBlob = function (...given) { top.drawn = [this.width, this.height]; return drawn.apply(this, given); };
  });
  const asked = () => page.evaluate(() => window.wanted ?? []);
  const lines = async (word) => (await page.read()).filter((line) => line.startsWith(word)).length;
";

// @spec BRING-022, BRING-041, BRING-042, BRING-043, BRING-044
#[test]
fn it_shows_the_camera_and_takes_a_picture() {
    driven_in(&door(ALLOWED, ""), "try", &format!("
  // needs a camera
  const page = await open(undefined, {{ permissions: ['camera'] }});
{NOTED}{}", "
  const live = () => page.evaluate(() => window.stream.getTracks().filter((track) => track.readyState === 'live').length);
  const inside = page.frameLocator('iframe');
  const mirrored = () => inside.locator('video').evaluate((film) => getComputedStyle(film).transform);
  assert.deepEqual(await asked(), []);
  await page.press('Show');
  await page.shows('Front door', 'started');
  assert.deepEqual(await asked(), ['environment']);
  assert.equal(await mirrored(), 'none');

  // The picture is a JPEG as large as the camera gives, and one press takes one.
  await inside.getByRole('button', { name: 'Take picture' }).click();
  await page.shows('picture 255 large');
  assert.deepEqual(await page.evaluate(() => window.drawn), await page.evaluate(() => {
    const { width, height } = window.stream.getVideoTracks()[0].getSettings();
    return [width, height];
  }));
  await wait(100);
  assert.equal(await lines('picture'), 1);

  // Toward the person it is a mirror, and the other camera is let go.
  await page.evaluate(() => { window.old = window.stream; });
  await page.press('Turn');
  await until(async () => await lines('started') === 2, 'the other one starting');
  assert.deepEqual(await asked(), ['environment', 'user']);
  assert.equal(await mirrored(), 'matrix(-1, 0, 0, 1, 0, 0)');
  assert.equal(await page.evaluate(() => window.old.getTracks()[0].readyState), 'ended');

  // Off once it is no longer shown, also when the person agrees too late.
  await page.press('Hide');
  await until(async () => await live() === 0, 'the camera going off');
  await page.evaluate(() => { window.slow = true; window.stream = undefined; });
  await page.press('Show');
  await until(async () => (await asked()).length === 3, 'the question');
  await page.press('Hide');
  await until(() => page.evaluate(() => !document.querySelector('iframe')), 'it going');
  await page.evaluate(() => window.agree());
  await wait(300);
  assert.equal(await page.evaluate(() => (window.stream?.getTracks() ?? []).filter((track) => track.readyState === 'live').length), 0);
  assert.equal(await lines('started'), 2);
  assert.deepEqual(page.troubles, []);
"));
}

// @spec BRING-041
#[test]
fn it_says_why_it_cannot_show() {
    driven_in(&door(ALLOWED, ""), "try", "
  // needs a camera
  // Without the permission the browser refuses, as a person can.
  const page = await open();
  await page.press('Show');
  await page.shows('failed the person did not allow the camera');
  assert.equal(await page.frameLocator('iframe').locator('p').innerText(), 'Front door: the person did not allow the camera');
  await page.press('Hide');
  await page.addInitScript(() => { navigator.mediaDevices.getUserMedia = () => Promise.reject(new DOMException('none', 'NotFoundError')); });
  await page.press('Show');
  await page.shows('failed there is no camera here');
  assert.deepEqual(page.troubles, []);
");
}

// @spec BRING-040
#[test]
fn lidra_itself_has_none() {
    let lone = Folder::with("try.lid", "goal Try \"Try something.\"\n\napp Try for Try\n  state count: Int = 1\n\nview Front(app_now: Try) { Words(\"{app_now.count}\") }\n\nfn main(screen: Screen, camera: Camera) { screen.run(Front) }\n");
    let ran = lone.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 1, "{}", ran.out);
    assert!(ran.err.contains("Camera"), "{}", ran.err);
}
