//! Looks and layout as a real browser draws them: docs/intent/looks.

mod common;
#[path = "page/driven.rs"]
mod driven;
use common::*;
use driven::*;

fn packed(code: &str) -> Folder {
    let folder = Folder::with("try.lid", code);
    for name in ["block.ttf", "red.png"] {
        folder.write(name, sample(name));
    }
    folder
}

// @spec LOOK-040, LOOK-043, LOOK-044, LOOK-045, LOOK-034, PAGE-032
#[test]
fn looks_are_drawn() {
    let folder = packed(
        "goal Try \"Try something.\"

app Try for Try
  state on: Bool = false

import block from file \"block.ttf\"
import red from file \"red.png\"

action switch() { on = not on }

const varied: List<Trait> = [
  Pressed([Corner(21)]),
  Hovered([Corner(22)]),
  Focused([Corner(23)]),
  Dark([Pad(Huge)]),
  Narrow([Width(111)]),
  Roomy([Width(333)]),
  Hovered([Narrow([Fade(0.5)])]),
]

view Front(app_now: Try) {
  Page(title: \"Looks\") {
    Button(label: \"Switch\", press: switch())
    Words(\"filled\", look: [Fill(Accent), Corner(7), Edge(paint: Alert, wide: 3), Pad(Large), Shade(Lifted), Width(210), Height(90)])
    Words(\"turned\", look: [Fade(0.5), Shift(across: 5, down: 6), Turn(10), Scale(1.5)])
    Words(\"large\", look: [Letter(Large), Weight(Bold)])
    Words(\"exact\", look: [Letter(Exactly(20)), Weight(Light)])
    Words(\"blended\", look: [Fill(Blend(from: Tint(light: 0x000080, dark: 0x000080), end: Tint(light: 0x800000, dark: 0x800000), turn: 90))])
    Words(\"blurred\", look: [Blur(8), Fill(Paper)])
    Words(\"faced\", look: [Face(block), Width(300)])
    Words(\"tinted\", look: [Fill(Tint(light: 0xFFEE00, dark: 0x220044))])
    Words(\"inked\", look: [Inked(Alert)])
    Words(\"later\", look: [Like([Pad(Small), Corner(4)]), Pad(Tiny)])
    Words(\"some words that need more room\", look: [Width(60), Height(20)])
    Words(\"gone\", look: [Hidden])
    Button(label: \"varied\", press: switch(), look: varied)
    Tile(label: \"picked\", press: switch(), selected: Some(app_now.on), look: [Selected([Corner(33)])]) { Words(\"inside\") }
    Picture(label: \"Red\", from: Packed(red), look: [Width(40), Height(30)])
    Picture(label: \"Far\", from: At(\"http://127.0.0.1:9/far.png\"))
    if app_now.on { Words(\"is on\") }
  }
}

const colors = Theme(
  paper: Tint(light: 0xFFFFFF, dark: 0x121316),
  panel: Tint(light: 0xF4F5F6, dark: 0x1C1E22),
  well: Tint(light: 0xE9EAEC, dark: 0x26292E),
  accent: Tint(light: 0x005533, dark: 0x66DDAA),
  alert: Tint(light: 0xB3261E, dark: 0xF2B8B5),
  ink: Tint(light: 0x17181A, dark: 0xF2F3F5),
  soft: Tint(light: 0x55585E, dark: 0xB4B8BF),
  narrow: 600,
  roomy: 840,
)

fn main(screen: Screen) { screen.run(Front, theme: colors) }
",
    );
    driven_in(&folder, "try", "
  const page = await open();
  const far = [];
  page.on('request', (one) => far.push(one.url()));
  assert.deepEqual(await page.look('filled', 'backgroundColor', 'color', 'borderRadius', 'borderTopWidth', 'borderTopColor', 'paddingLeft', 'width', 'height'), ['rgb(0, 85, 51)', 'rgb(255, 255, 255)', '7px', '3px', 'rgb(179, 38, 30)', '24px', '210px', '90px']);
  assert.notEqual(await page.look('filled', 'boxShadow'), 'none');
  assert.deepEqual(await page.look('turned', 'opacity', 'translate', 'rotate', 'scale'), ['0.5', '5px 6px', '10deg', '1.5']);
  assert.deepEqual(await page.look('large', 'fontSize', 'fontWeight'), ['24px', '700']);
  assert.deepEqual(await page.look('exact', 'fontSize', 'fontWeight'), ['20px', '300']);
  const [blend, on] = await page.look('blended', 'backgroundImage', 'color');
  assert.match(blend, /linear-gradient\\(90deg, .*0, 0, 128.*128, 0, 0/);
  assert.equal(on, 'rgb(255, 255, 255)');
  assert.equal(await page.look('blurred', 'backdropFilter'), 'blur(8px)');
  assert.match(await page.look('faced', 'fontFamily'), /system-ui/);
  await until(() => page.of('faced', (node) => { const range = document.createRange(); range.selectNodeContents(node); return Math.abs(range.getBoundingClientRect().width - 80) < 0.5; }), 'the packed font');
  assert.deepEqual(await page.look('tinted', 'backgroundColor', 'color'), ['rgb(255, 238, 0)', 'rgb(23, 24, 26)']);
  assert.equal(await page.look('inked', 'color'), 'rgb(179, 38, 30)');
  assert.deepEqual(await page.look('later', 'paddingLeft', 'borderRadius'), ['4px', '4px']);
  const grown = await page.box('some words that need more room');
  assert.ok(grown.width === 60 && grown.height > 60, JSON.stringify(grown));
  assert.ok(!(await page.read()).includes('gone'));

  // Variants, with no answer from the program.
  const seen = page.messages.length;
  const corner = () => page.look('varied', 'borderRadius');
  assert.equal(await corner(), '10px');
  await page.hover('text=varied');
  assert.equal(await corner(), '22px');
  await page.mouse.move(0, 0);
  assert.equal(await corner(), '10px');
  assert.ok((await page.box('varied')).width < 111);
  await page.setViewportSize({ width: 900, height: 600 });
  assert.equal((await page.box('varied')).width, 333);
  await page.setViewportSize({ width: 500, height: 600 });
  assert.equal((await page.box('varied')).width, 111);
  await page.hover('text=varied');
  assert.equal(await page.look('varied', 'opacity'), '0.5');
  await page.mouse.move(0, 0);
  assert.equal(await page.look('varied', 'opacity'), '1');
  await page.setViewportSize({ width: 800, height: 600 });
  assert.equal(await page.look('varied', 'paddingLeft'), '16px');
  await page.emulateMedia({ colorScheme: 'dark' });
  assert.equal(await page.look('varied', 'paddingLeft'), '40px');
  assert.equal(await page.look('filled', 'backgroundColor'), 'rgb(102, 221, 170)');
  assert.equal(await page.look('filled', 'color'), 'rgb(18, 19, 22)');
  assert.deepEqual(await page.look('tinted', 'backgroundColor', 'color'), ['rgb(34, 0, 68)', 'rgb(242, 243, 245)']);
  assert.equal(await page.evaluate(() => getComputedStyle(document.documentElement).backgroundColor), 'rgb(18, 19, 22)');
  await page.emulateMedia({ colorScheme: 'light' });
  assert.equal(page.messages.length, seen);
  assert.notEqual(await page.look('picked', 'borderRadius'), '33px');
  await page.press('picked');
  await page.shows('is on');
  assert.equal(await page.look('picked', 'borderRadius'), '33px');

  // The ring, unless the look has a `Focused` of its own.
  await page.mouse.click(2, 2);
  await page.keyboard.press('Tab');
  assert.equal(await page.evaluate(() => document.activeElement.textContent), 'Switch');
  assert.deepEqual(await page.look('Switch', 'outlineStyle', 'outlineColor'), ['solid', 'rgb(0, 85, 51)']);
  await page.keyboard.press('Tab');
  assert.equal(await corner(), '23px');
  assert.equal(await page.look('varied', 'outlineStyle'), 'none');
  assert.equal(await page.look('Switch', 'outlineStyle'), 'none');

  // Pictures: the packed one is drawn, and nothing is fetched with no network.
  assert.ok(await page.of('Red', () => { const it = document.querySelector('img[alt=Red]'); return it.complete && it.naturalWidth === 8; }).catch(() => page.evaluate(() => document.querySelector('img[alt=Red]').naturalWidth === 8)));
  await until(async () => (await page.read()).includes('Far'));
  assert.ok(await page.evaluate(() => { const it = [...document.querySelectorAll('.k-Picture')].at(-1); return it.tagName !== 'IMG' && it.innerText.includes('Far'); }));
  assert.ok(!far.some((url) => url.includes('far.png')));
  assert.deepEqual(page.troubles, []);

  // The person's own size of letters.
  await page.close();
  const large = await browser.browserType().launch({ args: ['--blink-settings=defaultFontSize=32'] });
  const second = await (await large.newContext()).newPage();
  await second.goto(await app.address);
  const size = await until(() => second.evaluate(() => { const it = [...document.querySelectorAll('.k-Words')].find((node) => node.textContent === 'large'); return it && getComputedStyle(it).fontSize; }), 'the second page');
  await large.close();
  assert.equal(size, '48px');
");
}

// @spec LOOK-041, LOOK-042, LOOK-046, LOOK-047, LAYER-012
#[test]
fn rows_grids_and_scrolls_are_laid_out() {
    driven(
        "goal Try \"Try something.\"

app Try for Try
  state asks: Bool = false
  state said: Text = \"\"

action ask(now: Bool) { asks = now }

action say(words: Text) { said = words }

const box: List<Trait> = [Width(50), Height(30)]

view Front(app_now: Try) {
  Page(title: \"Rooms\") {
    Column(gap: Small, look: [Width(400)]) {
      Row(gap: Medium, align: Middle, look: [Width(400)]) {
        Words(\"r1\", look: box)
        Words(\"r2\", look: [Share(1)])
        Words(\"r3\", look: [Share(2), Height(50)])
      }
      Row(gap: Tiny, wrap: true, look: [Width(120)]) {
        for at in 1 to 3 keyed at { Words(\"w{at}\", look: box) }
      }
      Row(gap: Small, look: [Width(300)]) {
        Field(label: \"Typed\", text: \"\")
        Button(label: \"Remove this one\", press: say(\"removed\"))
      }
      Column(align: End, look: [Width(400)]) { Words(\"c1\", look: box) }
      Column(align: Stretch, look: [Width(400)]) { Words(\"c2\") }
      Grid(columns: [Exactly(100), Share(1), Share(2)], gap: Small, look: [Width(400)]) {
        for at in 1 to 4 keyed at { Words(\"g{at}\", look: [Height(30)]) }
      }
      Stack(align: Middle, look: [Width(200), Height(80)]) {
        Words(\"under\", look: [Fill(Panel)])
        Words(\"over\", look: box)
      }
      Scroll(look: [Height(100), Width(200)]) {
        Column {
          Words(\"head\", look: [Stick(Top), Height(20)])
          for at in 1 to 20 keyed at { Words(\"line {at}\", look: [Height(20)]) }
        }
      }
      Prose(parts: [Plain(\"Read \"), Link(words: \"the terms\", press: say(\"terms\")), Styled(words: \" now\", look: [Weight(Bold)]), Plain(\".\")])
      Words(\"said {app_now.said}\")
      Hint(\"Asks first\") { Button(label: \"Ask\", press: ask(true)) }
      Menu(\"More\") { Button(label: \"Rename\", press: say(\"rename\")) }
    }
    if app_now.asks {
      Sheet(title: \"Sure?\", close: Some(ask(false))) { Button(label: \"Yes\", press: say(\"yes\")) }
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }
",
        "
  const page = await open();
  const near = (one, other, what) => assert.ok(Math.abs(one - other) < 0.6, `${what}: ${one} is not ${other}`);
  const is = async (name, wanted, against) => {
    const it = await page.box(name), from = against ? await page.box(against) : { left: 0, top: 0 };
    for (const [key, value] of Object.entries(wanted)) near(key === 'left' ? it.left - from.left : key === 'top' ? it.top - from.top : it[key], value, `${name} ${key}`);
  };
  const share = (400 - 50 - 32) / 3;
  await is('r1', { width: 50, height: 30 });
  await is('r2', { left: 66, width: share }, 'r1');
  await is('r3', { left: 66 + share + 16, top: -10, width: share * 2, height: 50 }, 'r1');
  await is('w2', { left: 54, top: 0 }, 'w1');
  await is('w3', { left: 0, top: 34 }, 'w1');
  // A box to type in gives way before words are broken.
  await is('Remove this one', { height: 44, right: (await page.box('r1')).left + 300 });
  await is('c1', { left: 350 }, 'r1');
  await is('c2', { width: 400 });
  const part = (400 - 100 - 16) / 3;
  await is('g2', { left: 108, top: 0 }, 'g1');
  await is('g3', { left: 108 + part + 8 }, 'g1');
  await is('g4', { left: 0, top: 38 }, 'g1');
  await is('under', { width: 200, height: 80 });
  await is('over', { left: 75, top: 25, width: 50 }, 'under');

  const top = (await page.box('head')).top;
  await page.of('head', (node) => { node.closest('.k-Scroll').scrollTop = 200; });
  near((await page.box('head')).top, top, 'a stuck heading');
  assert.ok((await page.box('line 1')).top < top);

  await page.shows('Read the terms now.', 'the terms');
  assert.equal(await page.evaluate(() => { const it = document.querySelector('.k-Prose'); return it.tagName + it.querySelectorAll('br, div').length; }), 'P0');
  await page.press('the terms');
  await page.shows('said terms');

  // Above everything else, each opened as a person opens it.
  const front = (words) => page.evaluate((words) => {
    const node = [...document.querySelectorAll('.e, h2')].filter((node) => node.textContent.trim() === words).at(-1), box = node.getBoundingClientRect();
    const top = document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2);
    return !!top && (node.contains(top) || top.contains(node));
  }, words);
  assert.equal(await page.evaluate(() => document.querySelector('.k-Hint').matches(':popover-open')), false);
  await page.evaluate(() => [...document.querySelectorAll('button')].find((node) => node.textContent === 'Ask').focus());
  await page.keyboard.press('Shift');
  await page.hover('text=Ask');
  await until(() => page.evaluate(() => document.querySelector('.k-Hint').matches(':popover-open')), 'the hint');
  await page.mouse.move(0, 0);
  await page.getByRole('button', { name: 'More' }).click();
  assert.ok(await front('Rename'));
  await page.getByRole('button', { name: 'Rename' }).click();
  await page.shows('said rename');
  assert.equal(await page.evaluate(() => !!document.querySelector('.k-Menu > .in:popover-open')), false);
  await page.press('Ask');
  await until(() => page.evaluate(() => !!document.querySelector('dialog.k-Sheet[open]')), 'the sheet');
  assert.ok(await front('Sure?'));
  assert.equal(await page.getByRole('dialog', { name: 'Sure?' }).count(), 1);
  await page.keyboard.press('Escape');
  await until(async () => !(await page.read()).includes('Sure?'), 'the sheet to close');
  assert.deepEqual(page.troubles, []);

  // Someone who writes from right to left.
  await page.close();
  const other = await open(undefined, { locale: 'ar-EG' });
  const first = await other.box('r1'), last = await other.box('r3');
  assert.ok(first.left > last.left, `${first.left} ${last.left}`);
",
    );
}
