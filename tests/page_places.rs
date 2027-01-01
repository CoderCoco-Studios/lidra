//! Corners, edges and popups as a real browser draws them: docs/intent/places.

mod common;
#[path = "page/driven.rs"]
mod driven;
use driven::*;

const TOP: &str = "app Try \"Try something.\"
  state open: Text = \"\"
  state said: Text = \"nothing\"

action show(name: Text) { open = name }
action flip(name: Text) { open = if open == name { \"\" } else { name } }
action say(words: Text) { said = words }

";

// @spec PLACE-001, PLACE-002, PLACE-010, PLACE-011, PLACE-012, PLACE-013
#[test]
fn corners_and_edges() {
    driven(
        &format!(
            "{TOP}view Front(it: Try) {{
  Page(title: \"Edges\") {{
    Words(\"said {{it.said}}\")
    Stack(align: Middle, look: [Width(200), Height(100), Edge(paint: Soft, wide: 0)]) {{
      Words(\"middle\")
      Words(\"badge\", look: [Placed(across: End, down: Start), Fill(Alert), Width(50), Height(20)])
      Words(\"small\", look: [Placed(across: Start, down: Start), Fill(Accent)])
      Words(\"foot\", look: [Placed(across: Stretch, down: End), Fill(Accent)])
    }}
    Column {{ for at in 1 to 60 keyed at {{ Words(\"line {{at}}\") }} }}
    Words(\"last\")
    Column {{ Column(look: [Width(100)]) {{
      Row(gap: Small, align: Middle, look: [Pinned(Bottom), Fill(Panel), Pad(Small)]) {{
        Button(label: \"Pay\", press: say(\"paid\"))
        Button(label: \"Ask\", press: show(\"ask\"))
        if it.said == \"paid\" {{ Words(\"thanks\", look: [Height(200)]) }}
      }}
    }} }}
    Words(\"news\", look: [Pinned(Top), Width(300), Height(30), Fill(Accent)])
    if it.open == \"ask\" {{
      Sheet(title: \"Sure?\", close: Some(show(\"\"))) {{
        Column {{ for at in 1 to 60 keyed at {{ Words(\"row {{at}}\") }} }}
        Row(look: [Pinned(Bottom), Fill(Panel)]) {{ Button(label: \"Yes\", press: say(\"yes\")) }}
      }}
    }}
  }}
}}
fn main(screen: system.Screen) {{ screen.run(Front) }}
"
        ),
        "
  const page = await open();
  const near = (one, other, what) => assert.ok(Math.abs(one - other) < 1, `${what}: ${one} is not ${other}`);
  const middle = await page.box('middle'), badge = await page.box('badge'), small = await page.box('small'), foot = await page.box('foot');
  near(badge.width, 50, 'badge width');
  near(foot.width, 200, 'foot width');
  near(badge.left + 50, foot.left + 200, 'badge end');
  near(badge.top, small.top, 'both at the start');
  near(foot.top + foot.height, badge.top + 100, 'foot end');
  assert.ok(small.width < 100, 'small covers only its own room');
  near(middle.left + middle.width / 2, foot.left + 100, 'middle');

  // Held to the edges, though its parent is narrow and out of sight.
  const bar = () => page.evaluate(() => { const box = [...document.querySelectorAll('.k-Button')].find((node) => node.textContent === 'Pay').parentElement.getBoundingClientRect(); return { left: box.left, top: box.top, width: box.width, height: box.height, bottom: box.bottom }; });
  const wide = await page.evaluate(() => document.documentElement.clientWidth);
  for (const to of [0, 500, 100000]) {
    await page.evaluate((to) => scrollTo(0, to), to);
    const at = await bar(), news = await page.box('news');
    near(at.bottom, 600, `the bar's edge at ${to}`);
    near(at.left, 0, 'the start');
    near(at.width, wide, 'the whole edge');
    near(news.top, 0, `the news at ${to}`);
    near(news.left, (wide - 300) / 2, 'in the middle');
  }
  // The page leaves room, also when the bar grows.
  const clear = async () => (await page.box('last')).bottom <= (await bar()).top;
  assert.ok(await clear(), 'the last line is not covered');
  await page.evaluate(() => scrollTo(0, 0));
  assert.ok((await page.box('said nothing')).top >= 30, 'the title is not covered');
  await page.press('Pay');
  await page.shows('thanks');
  await until(async () => { await page.evaluate(() => scrollTo(0, 100000)); return clear(); }, 'room for the larger bar');

  // In a sheet it holds to the edge of the sheet, and the sheet lies over the bar.
  await page.press('Ask');
  await page.shows('Sure?');
  const sheet = await page.evaluate(() => { const box = document.querySelector('dialog.k-Sheet').getBoundingClientRect(); return { top: box.top, bottom: box.bottom }; });
  const yes = await page.box('Yes');
  assert.ok(yes.top > sheet.top + 100 && yes.top + yes.height <= sheet.bottom + 1, `${JSON.stringify(yes)} ${JSON.stringify(sheet)}`);
  await page.getByRole('button', { name: 'Yes' }).click();
  await page.shows('said yes');
  assert.deepEqual(page.troubles, []);
",
    );
}

// @spec PLACE-022, PLACE-023, PLACE-024, PLACE-025, PLACE-026, PLACE-027
#[test]
fn a_popup_stands_beside_its_block() {
    driven(
        &format!(
            "{TOP}view Inner(it: Try) {{
  Column(gap: Small) {{
    Words(\"which day\", tone: Strong)
    Grid(columns: [Fit, Fit, Exactly(50)]) {{ for at in 1 to 6 keyed at {{ Button(label: \"d{{at}}\", press: say(\"d\")) }} }}
    Button(label: \"Mon\", press: say(\"mon\"))
    Popup(shows: Words(\"deeper\"), open: it.open == \"deep\", close: show(\"day\")) {{ Button(label: \"More\", press: show(\"deep\")) }}
  }}
}}
view Front(it: Try) {{
  Page(title: \"Popups\") {{
    Words(\"said {{it.said}}\")
    Words(\"open {{it.open}}\")
    Row(gap: Small) {{
      Popup(shows: Inner(it), open: it.open == \"day\" or it.open == \"deep\", close: show(\"\")) {{ Button(label: \"Pick a day\", press: flip(\"day\")) }}
      Popup(shows: Words(\"to the side\"), open: it.open == \"side\", close: show(\"\"), side: End, align: Middle, look: [Fill(Accent), Pad(Small)]) {{ Button(label: \"Side\", press: flip(\"side\")) }}
      Button(label: \"Other\", press: say(\"other\"))
    }}
    Column {{ for at in 1 to 60 keyed at {{ Words(\"line {{at}}\") }} }}
    Popup(shows: Words(\"up here\", look: [Height(120)]), open: it.open == \"low\", close: show(\"\"), align: Stretch) {{ Button(label: \"Lowest of them all here\", press: flip(\"low\")) }}
  }}
}}
fn main(screen: system.Screen) {{ screen.run(Front) }}
"
        ),
        "
  const page = await open();
  const near = (one, other, what) => assert.ok(Math.abs(one - other) < 1.5, `${what}: ${one} is not ${other}`);
  const box = () => page.evaluate(() => { const node = document.querySelector('.k-Popup'); if (!node) return null; const box = node.getBoundingClientRect(); return { left: box.left, top: box.top, right: box.right, bottom: box.bottom, width: box.width, seen: getComputedStyle(node).visibility === 'visible', fill: getComputedStyle(node).backgroundColor }; });
  const active = () => page.evaluate(() => document.activeElement.textContent);

  // Below, with the starts in line, on the theme's panel. The keyboard stays.
  await page.getByRole('button', { name: 'Pick a day' }).focus();
  await page.keyboard.press('Enter');
  await page.shows('which day');
  let button = await page.box('Pick a day'), it = await box();
  near(it.left, button.left, 'start');
  assert.ok(it.top >= button.bottom && it.top < button.bottom + 12, `${it.top} ${button.bottom}`);
  assert.notEqual(it.fill, 'rgba(0, 0, 0, 0)');
  assert.equal(await active(), 'Pick a day');
  await page.keyboard.press('Tab');
  assert.equal(await active(), 'd1');

  // It is as wide as what it holds, and strong words are bold, not filled as a button is.
  const last = await page.box('d3');
  assert.ok(last.right <= it.right && last.left > it.left + 100, `${JSON.stringify(last)} ${JSON.stringify(it)}`);
  assert.equal(await page.evaluate(() => getComputedStyle(document.querySelector('.k-Popup .k-Words')).backgroundColor), 'rgba(0, 0, 0, 0)');

  // It follows its block, and is out of sight with it.
  await page.evaluate(() => scrollTo(0, 60));
  await until(async () => { button = await page.box('Pick a day'), it = await box(); return Math.abs(it.top - button.bottom) < 12; }, 'the popup to follow');
  await page.evaluate(() => scrollTo(0, 900));
  await until(async () => !(await box()).seen, 'the popup to hide');
  await page.evaluate(() => scrollTo(0, 0));
  await until(async () => (await box()).seen, 'the popup to come back');

  // One press closes one, and a press inside closes none.
  await page.getByRole('button', { name: 'More' }).click();
  await page.shows('deeper', 'open deep');
  await page.getByText('which day').click();
  await page.shows('open day');
  assert.ok(!(await page.read()).includes('deeper'));
  await page.getByRole('button', { name: 'Mon' }).click();
  await page.shows('said mon', 'open day');

  // Escape closes the last one, and the keyboard goes back.
  await page.keyboard.press('Escape');
  await page.shows('open');
  await until(async () => (await active()) === 'Pick a day', 'the keyboard to go back');

  // The block's own button opens and closes, with no press outside in between.
  await page.getByRole('button', { name: 'Pick a day' }).click();
  await page.shows('open day');
  await page.getByRole('button', { name: 'Pick a day' }).click();
  await until(async () => (await box()) === null, 'the popup to close');
  await wait(100);
  assert.equal(await box(), null);

  // A press elsewhere closes it, and does what it says.
  await page.getByRole('button', { name: 'Pick a day' }).click();
  await page.shows('open day');
  await page.getByRole('button', { name: 'Other' }).click();
  await page.shows('open', 'said other');

  await page.getByRole('button', { name: 'Side' }).click();
  await page.shows('to the side');
  button = await page.box('Side'), it = await box();
  assert.ok(it.left >= button.left + button.width, 'at the end');
  near((it.top + it.bottom) / 2, button.top + button.height / 2, 'middles in line');
  await page.keyboard.press('Escape');

  // With no room below, it goes above, at least as wide as its block.
  await page.evaluate(() => scrollTo(0, 100000));
  await page.getByRole('button', { name: 'Lowest' }).click();
  await page.shows('up here');
  button = await page.box('Lowest of them all here'), it = await box();
  assert.ok(it.bottom <= button.top, `${it.bottom} ${button.top}`);
  assert.ok(it.width >= button.width - 1, 'as wide');
  assert.deepEqual(page.troubles, []);

  // Someone who writes from right to left.
  await page.close();
  const other = await open(undefined, { locale: 'ar-EG' });
  await other.getByRole('button', { name: 'Side' }).click();
  await other.shows('to the side');
  const side = await other.box('Side'), there = await other.box('to the side');
  assert.ok(there.left + there.width <= side.left, 'the end is at the left');
",
    );
}

// @spec PLACE-030, PLACE-040
#[test]
fn a_menus_list_has_a_look() {
    driven(
        &format!(
            "{TOP}view Front(it: Try) {{
  Page(title: \"Menus\") {{
    Words(\"said {{it.said}}\")
    Menu(label: \"Plain\", look: [Fill(Accent), Corner(3)]) {{ Button(label: \"One\", press: say(\"one\")) }}
    Menu(label: \"Dressed\", list: [Fill(Tint(light: 0x102030, dark: 0x102030)), Corner(2), Pad(Large), Width(222)]) {{ Tile(label: \"Two\", press: say(\"two\")) {{ Words(\"Two\") }} }}
    Grid(columns: [Exactly(100), Exactly(100)]) {{
      Popup(shows: Words(\"up\"), open: true, close: say(\"closed\")) {{ Words(\"g1\") }}
      Shortcut(label: \"Say\", keys: [Character(\"s\")], press: say(\"key\"))
      Hint(\"why\") {{ Words(\"g2\") }}
      Words(\"g3\")
    }}
  }}
}}
fn main(screen: system.Screen) {{ screen.run(Front) }}
"
        ),
        "
  const page = await open();
  const list = () => page.evaluate(() => { const node = document.querySelector('.k-Menu > .in:popover-open'); if (!node) return null; const style = getComputedStyle(node); return { fill: style.backgroundColor, corner: style.borderRadius, pad: style.paddingTop, wide: node.offsetWidth }; });
  const button = (name) => page.evaluate((name) => { const node = [...document.querySelectorAll('.k-Menu > button')].find((node) => node.textContent === name); return { fill: getComputedStyle(node).backgroundColor, up: getComputedStyle(node.parentElement).backgroundColor }; }, name);
  const [g1, g2, g3] = [await page.box('g1'), await page.box('g2'), await page.box('g3')];
  assert.ok(g2.top === g1.top && g2.left - g1.left === 100 && g3.left === g1.left && g3.top > g1.top, JSON.stringify([g1, g2, g3]));
  await page.keyboard.press('Escape');
  await page.shows('said closed');

  await page.getByRole('button', { name: 'Plain' }).click();
  const plain = await until(list, 'the list');
  await page.getByRole('button', { name: 'One' }).click();
  await page.shows('said one');
  await page.getByRole('button', { name: 'Dressed' }).click();
  const dressed = await until(list, 'the other list');
  assert.deepEqual({ ...dressed, pad: 0 }, { fill: 'rgb(16, 32, 48)', corner: '2px', pad: 0, wide: 222 });
  assert.notEqual(plain.fill, dressed.fill);
  assert.equal(plain.corner, '12px');
  await page.getByRole('button', { name: 'Two' }).click();
  await page.shows('said two');
  assert.deepEqual(page.troubles, []);
",
    );
}
