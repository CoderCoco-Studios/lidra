//! Rows that grow, progress and larger boxes to type in, as a page in a real browser:
//! docs/intent/terminal and docs/intent/page.

mod common;
#[path = "page/driven.rs"]
mod driven;
use driven::*;

/// A chat whose box to type in offers commands.
const CHAT: &str = "goal Try \"Try something.\"

app Try for Try on page, terminal
  state rows: Int = 40
  state sent: List<Text> = []

action more() { rows += 5 }

action send(words: Text) { sent = sent.add(words) }

view Front(it: Try) {
  state draft: Text = \"\"
  action typed(letters: Text) { draft = letters }
  action submit() -> Action {
    const words = draft
    draft = \"\"
    send(words)
  }
  Page(title: \"Chat\") {
    Column(gap: Medium) {
      Feed(label: \"Rows\", look: [Share(1)]) {
        for at in 1 to it.rows keyed at { Words(\"Row {at}\") }
        for at, words in it.sent keyed at { Words(\"> {words}\") }
      }
      Progress(label: \"Copying\", part: Some(0.4))
      Progress(label: \"Waiting\")
      Field(
        label: \"Say\",
        text: draft,
        change: Some(typed),
        enter: Some(submit()),
        lines: 3,
        offers: if draft.starts_with(\"/\") { [\"/help\", \"/quit\"] } else { [] },
      )
      Field(label: \"Notes\", text: \"\", lines: 3)
      Button(label: \"More\", press: more())
      Words(\"In a window\", look: [InTerminal([Hidden])])
      Words(\"In a terminal\", look: [InWindow([Hidden])])
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }
";

// @spec TERM-020, TERM-021, TERM-022, TERM-036
#[test]
fn a_feed_fills_the_page_and_follows_its_newest_row() {
    driven(CHAT, "
  const page = await open();
  await page.shows('Row 40', 'Copying: 40%', 'Waiting', 'In a window');
  assert.ok(!(await page.read()).includes('In a terminal'));
  assert.equal(await page.evaluate(() => document.documentElement.scrollHeight), 600);
  const feed = page.getByRole('log', { name: 'Rows' });
  const seen = (words) => page.evaluate((words) => {
    const box = document.querySelector('.k-Feed').getBoundingClientRect();
    const row = [...document.querySelectorAll('.k-Feed .k-Words')].find((node) => node.textContent === words).getBoundingClientRect();
    return row.top >= box.top - 1 && row.bottom <= box.bottom + 1;
  }, words);
  assert.ok((await feed.boundingBox()).height > 100);
  await until(() => seen('Row 40'));
  await page.press('More');
  await until(() => seen('Row 45'));
  await feed.hover();
  await page.mouse.wheel(0, -2000);
  await until(() => seen('Row 1'));
  await page.press('More');
  await until(() => page.getByRole('button', { name: '5 new' }).count());
  assert.ok(await seen('Row 1'));
  await page.getByRole('button', { name: '5 new' }).click();
  await until(() => seen('Row 50'));
  await until(async () => !(await page.getByRole('button', { name: /new$/ }).isVisible()));
  await page.press('More');
  await until(() => seen('Row 55'));
  assert.equal(await page.getByRole('progressbar', { name: 'Copying' }).evaluate((node) => node.value), 0.4);
  assert.equal(await page.getByRole('progressbar', { name: 'Waiting' }).evaluate((node) => node.position), -1);
");
}

// @spec TERM-020, TERM-023
#[test]
fn a_field_grows_and_offers_words() {
    driven(CHAT, "
  const page = await open();
  const box = page.getByLabel('Say'), notes = page.getByLabel('Notes');
  const tall = async (one = box) => (await one.boundingBox()).height;
  await box.focus();
  const one = await tall();
  await page.keyboard.type('a');
  await page.keyboard.press('Shift+Enter');
  await page.keyboard.type('b');
  assert.equal(await box.inputValue(), 'a\\nb');
  const two = await tall();
  assert.ok(two > one * 1.5, `${one} ${two}`);
  for (let at = 0; at < 6; at++) await page.keyboard.press('Shift+Enter');
  assert.ok((await tall()) < one * 3.6, String(await tall()));
  await box.fill('hi');
  await box.press('Enter');
  await page.shows('> hi', 'Say:');
  await until(async () => (await tall()) === one);
  await notes.focus();
  await page.keyboard.type('x');
  await page.keyboard.press('Enter');
  assert.equal(await notes.inputValue(), 'x\\n');
  await box.focus();
  await page.keyboard.type('/');
  const offers = page.getByRole('option');
  await until(async () => (await offers.count()) === 2);
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('ArrowDown');
  assert.equal(await page.getByRole('option', { selected: true }).textContent(), '/quit');
  await page.keyboard.press('Enter');
  assert.equal(await box.inputValue(), '/quit');
  await until(async () => (await offers.count()) === 0);
  assert.deepEqual(page.sent.at(-1).Changed.text, '/quit');
  await box.press('Enter');
  await page.shows('> /quit');
  await page.keyboard.type('/');
  await page.getByRole('option', { name: '/help' }).click();
  assert.equal(await box.inputValue(), '/help');
  await box.fill('/');
  await until(async () => (await offers.count()) === 2);
  await page.keyboard.press('Escape');
  await until(async () => (await offers.count()) === 0);
");
}

// @spec VIEW-042, PAGE-013
#[test]
fn a_field_is_cleared_however_fast_a_person_types() {
    driven(CHAT, "
  const page = await open();
  const box = page.getByLabel('Say');
  for (const words of ['rain', 'sun', 'wind']) {
    await box.evaluate((node, words) => {
      for (const letter of words) {
        node.value += letter;
        node.dispatchEvent(new InputEvent('input', { bubbles: true, data: letter }));
      }
      node.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }));
    }, words);
    await page.shows(`> ${words}`);
  }
  await until(async () => (await box.inputValue()) === '');
");
}
