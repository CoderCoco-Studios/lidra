//! Motion and drawings as a real browser shows them: docs/intent/motion and
//! docs/intent/drawing.

mod common;
#[path = "page/driven.rs"]
mod driven;
use driven::*;

const CARDS: &str = "goal Try \"Try something.\"

app Try for Try
  state big: Bool = false
  state names: List<Text> = [\"a\", \"b\", \"c\"]
  state shown: Bool = false
  state place: Point = Point(across: 0, down: 0)
  state said: Text = \"\"

action grow() { big = not big }

action turn() { names = [\"c\", \"b\", \"a\"] }

action show() { shown = not shown }

action dropped(let_go: Drop) {
  const onto = let_go.onto else \"nowhere\"
  said = \"{let_go.across} {let_go.down} {onto}\"
  if let_go.onto is Some(_) {
    place = Point(across: place.across + let_go.across, down: place.down + let_go.down)
  }
}

const slowly: Trait = Moves(Timed(over: 1.seconds, curve: Linear))

fn moving(big: Bool) -> List<Trait> {
  [
    slowly,
    Width(if big { 200 } else { 100 }),
    Shift(across: if big { 300 } else { 0 }, down: 0),
    Fill(if big { Accent } else { Panel }),
  ]
}

view Front(app_now: Try) {
  Page(title: \"Cards\") {
    Row(gap: Small) {
      Button(label: \"Grow\", press: grow())
      Button(label: \"Turn\", press: turn())
      Button(label: \"Show\", press: show())
    }
    Words(\"carried\", look: moving(app_now.big))
    Words(\"jumps\", look: [Width(if app_now.big { 200 } else { 100 })])
    Row {
      for name in app_now.names keyed name { Words(name, look: [slowly, Width(80)]) }
    }
    if app_now.shown {
      Button(label: \"comes\", press: turn(), look: [Entering([Fade(0), Shift(across: 100, down: 0)]), Leaving([Fade(0)]), slowly])
    }
    Drag(
      label: \"card\",
      along: Both,
      drop: fn(let_go) { dropped(let_go) },
      look: [Shift(across: app_now.place.across, down: app_now.place.down), Moves(Spring(0.2)), Width(80), Height(50), Fill(Panel), Dragged([Corner(31)])],
    ) {
      Words(\"Card\")
    }
    Drag(label: \"flat\", along: Across, drop: fn(let_go) { dropped(let_go) }, look: [Width(80)]) { Words(\"Flat\") }
    Landing(label: \"Bin\", look: [Width(300), Height(120), Fill(Well)]) { Words(\"Bin here\") }
    Words(\"dropped {app_now.said}\")
  }
}

fn main(screen: Screen) { screen.run(Front) }
";

// @spec MOVE-020, MOVE-021, MOVE-022, MOVE-023, MOVE-024, MOVE-025, MOVE-026, LAYER-011
#[test]
fn what_changes_travels_there() {
    driven(CARDS, "
  const page = await open();
  await wait(100);
  const at = async (name) => (await page.box(name)).left;
  const from = await at('carried');
  const between = (one, low, high, what) => assert.ok(one > low && one < high, `${what}: ${one} is not between ${low} and ${high}`);
  assert.equal((await page.box('carried')).width, 100);

  // Everything of it travels together, and the program is not asked.
  await page.press('Grow');
  await until(async () => (await page.box('jumps')).width === 200);
  const seen = page.messages.length;
  await wait(250);
  between(await at('carried') - from, 30, 260, 'half way');
  between((await page.box('carried')).width, 105, 190, 'half as wide');
  assert.notEqual(await page.look('carried', 'backgroundColor'), 'rgb(11, 87, 208)');
  // It turns round from where it is.
  const [before, after] = await page.evaluate(async () => {
    const node = [...document.querySelectorAll('.e')].find((node) => node.textContent === 'carried');
    const left = () => node.getBoundingClientRect().left;
    [...document.querySelectorAll('button')].find((node) => node.textContent === 'Grow').click();
    const first = document.querySelector('.k-Words:nth-of-type(2)');
    let last = left();
    for (;;) {
      await new Promise(requestAnimationFrame);
      const now = left();
      if (now < last || performance.now() > 1e6) return [last, now];
      last = now;
    }
  });
  between(before - after, -1, 30, 'the turn');
  await until(async () => Math.abs(await at('carried') - from) < 0.1, 'the way back');
  assert.equal(page.messages.length, seen + 1);

  // The same element goes to its new place in the list.
  await page.of('a', (node) => (node.mark = 'mine'));
  const first = await at('a'), last = await at('c');
  await page.press('Turn');
  await until(async () => (await page.read()).join().includes('c,b,a'));
  await wait(200);
  assert.equal(await page.of('a', (node) => node.mark), 'mine');
  between(await at('a'), first + 5, last - 5, 'a on its way');
  await until(async () => await at('a') === last && await at('c') === first, 'both there');

  // Coming and leaving.
  await page.press('Show');
  await page.shows('comes');
  const [faded] = await page.look('comes', 'opacity', 'translate');
  between(Number(faded), -0.01, 0.6, 'coming');
  await until(async () => await page.look('comes', 'opacity') === '1');
  await page.press('Show');
  await until(async () => !(await page.read()).includes('comes'));
  await wait(150);
  const going = () => page.evaluate(() => { const node = document.querySelector('[data-leaving]'); return node && [Number(getComputedStyle(node).opacity), node.matches('[inert], [inert] *'), node.isConnected]; });
  const [faint, dead] = await going();
  between(faint, 0.2, 0.98, 'leaving');
  assert.ok(dead);
  await until(async () => !(await going()), 'it to have left');

  // Less motion: no travel, and a short fade at most.
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.press('Grow');
  await until(async () => (await page.box('jumps')).width === 200);
  await wait(30);
  assert.ok(Math.abs(await at('carried') - from - 300) < 0.1, `${await at('carried') - from}`);
  assert.ok(await page.evaluate(() => document.getAnimations().every((one) => one.effect.getComputedTiming().duration <= 200)));
  assert.deepEqual(page.troubles, []);
");
}

// @spec MOVE-027, MOVE-028, MOVE-029
#[test]
fn a_drag_follows_the_pointer_and_the_keys() {
    driven(CARDS, "
  const page = await open();
  const home = await page.box('card'), bin = await page.box('Bin');
  const drags = () => page.sent.filter((one) => one.Dropped);
  await page.mouse.move(home.left + 10, home.top + 10);
  await page.mouse.down();
  for (let at = 1; at <= 10; at++) await page.mouse.move(home.left + 10 + at * 10, home.top + 10 + at * 2);
  const held = await page.box('card');
  const near = (one, other) => assert.ok(Math.abs(one - other) < 0.6, `${one} is not ${other}`);
  near(held.left - home.left, 100), near(held.top - home.top, 20);
  await until(async () => await page.look('card', 'borderRadius') === '31px', 'the dragged look');
  assert.equal(page.sent.filter((one) => !one.Hello).length, 0);
  // Let go over nothing, it goes back.
  await page.mouse.up();
  await page.shows('dropped 100 20 nowhere');
  assert.equal(drags().length, 1);
  await until(async () => { const now = await page.box('card'); return Math.abs(now.left - home.left) < 0.5 && Math.abs(now.top - home.top) < 0.5; }, 'home again');
  await until(async () => await page.look('card', 'borderRadius') === '0px', 'its own look');

  await wait(1500);

  // It can be caught again on its way.
  await page.mouse.move(home.left + 10, home.top + 10);
  await page.mouse.down();
  await page.mouse.move(home.left + 210, home.top + 10);
  await wait(100);
  await page.mouse.up();
  await page.mouse.move(home.left + 110, home.top + 10);
  await until(async () => (await page.box('card')).left - home.left < 100);
  const caught = await page.evaluate(() => {
    const node = document.querySelector('[aria-label=card]'), left = () => node.getBoundingClientRect().left;
    const told = (kind, clientX) => node.dispatchEvent(new PointerEvent(kind, { bubbles: true, button: 0, clientX, clientY: 200, pointerId: 1 }));
    node.setPointerCapture = () => {};
    const before = left();
    told('pointerdown', 100);
    const after = left();
    told('pointermove', 150);
    const moved = left();
    told('pointerup', 150);
    delete node.setPointerCapture;
    return [after - before, moved - after];
  });
  near(caught[0], 0), near(caught[1], 50);
  await until(() => drags().length === 3);
  await wait(1500);
  near((await page.box('card')).left, home.left);

  // Let go over a landing, it stays where the program puts it.
  const down = Math.round(bin.top - home.top + 40);
  await page.mouse.move(home.left + 10, home.top + 10);
  await page.mouse.down();
  await page.mouse.move(home.left + 40, home.top + 60);
  await page.mouse.move(home.left + 60, home.top + 10 + down);
  await wait(100);
  await page.mouse.up();
  await page.shows(`dropped 50 ${down} Bin`);
  const rest = await page.box('card');
  assert.ok(Math.abs(rest.left - home.left - 50) < 3 && Math.abs(rest.top - home.top - down) < 3, JSON.stringify([home, rest]));
  assert.equal(drags().length, 4);

  // One that goes across only, by the arrow keys.
  const flat = await page.box('flat');
  await page.of('flat', (node) => node.focus());
  for (const key of ['ArrowRight', 'ArrowRight', 'ArrowDown', 'ArrowRight']) await page.keyboard.press(key);
  assert.equal((await page.box('flat')).left - flat.left, 30);
  assert.equal(drags().length, 4);
  await page.keyboard.press('Enter');
  await page.shows('dropped 30 0 nowhere');
  assert.equal(drags().length, 5);
  assert.deepEqual(page.troubles, []);
");
}

// @spec DRAW-030, DRAW-031, DRAW-032, DRAW-033, DRAW-034, DRAW-035, DRAW-036, PAGE-014
#[test]
fn drawings_are_drawn() {
    driven("goal Try \"Try something.\"

app Try for Try
  state far: Decimal = 10
  state pressed: Int = 0
  state ticks: Int = 0
  state longest: Decimal = 0
  state keys: Text = \"\"
  state pointer: Text = \"none\"
  state runs: Bool = false

action go() { far = 110 }

action spot() { pressed += 1 }

action start() { runs = true }

action tick(now: Tick) {
  ticks += 1
  if now.passed.in_seconds() > longest { longest = now.passed.in_seconds() }
  for key in now.pressed { keys = \"{keys}{key_words(key)}\" }
  if now.pointer is Some(at) { pointer = \"{at.across} {at.down}\" }
}

fn key_words(key: Key) -> Text {
  match key {
    ArrowLeft => \"left \"
    Character(letter) => \"{letter} \"
    _ => \"other \"
  }
}

fn shapes(room: Size, far: Decimal) -> List<Shape> {
  [
    Painted(look: [Fill(Tint(light: 0x0000FF, dark: 0x0000FF))], shapes: [Box(left: 0, top: 0, wide: room.wide, tall: 20)]),
    Painted(look: [Fill(Tint(light: 0xFF0000, dark: 0xFF0000))], shapes: [Box(left: 0, top: 0, wide: 10, tall: 10)]),
    Painted(look: [Edge(paint: Tint(light: 0x00FF00, dark: 0x00FF00), wide: 4)], shapes: [Line(from: Point(across: 0, down: 40), end: Point(across: 50, down: 40))]),
    Painted(
      look: [Fill(Tint(light: 0x112233, dark: 0x112233))],
      shapes: [
        Path(from: Point(across: 60, down: 30), legs: [Straight(Point(across: 90, down: 30)), Straight(Point(across: 90, down: 60)), Straight(Point(across: 60, down: 60))], closed: true),
        Oval(left: 100, top: 30, wide: 30, tall: 30),
      ],
    ),
    Letters(words: \"IIIIIIII\", place: Point(across: room.wide, down: 80), anchor: End),
    Part(label: \"a part\", shapes: [Painted(look: [Fill(Tint(light: 0xFF00FF, dark: 0xFF00FF)), Moves(Timed(over: 1.seconds, curve: Linear))], shapes: [Box(left: far, top: 100, wide: 20, tall: 20)])]),
    Spot(label: \"a spot\", press: spot(), shapes: [Painted(look: [Fill(Tint(light: 0x00FFFF, dark: 0x00FFFF))], shapes: [Box(left: 200, top: 100, wide: 40, tall: 30)])]),
  ]
}

view Front(app_now: Try) {
  Page(title: \"Drawn\") {
    Drawing(label: \"Picture\", draw: fn(room) { shapes(room, far: app_now.far) }, look: [Height(150)])
    Row(gap: Small) {
      Button(label: \"Go\", press: go())
      Button(label: \"Start\", press: start())
    }
    Words(\"pressed {app_now.pressed}\")
    if app_now.runs {
      Drawing(label: \"Game\", draw: fn(_) { [Box(left: Decimal(app_now.ticks), top: 0, wide: 5, tall: 5)] }, frame: Some(tick))
      Words(\"keys {app_now.keys}\")
      Words(\"at {app_now.pointer}\")
      Words(\"ticks {app_now.ticks}\")
      Words(\"longest {app_now.longest}\")
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }
".replace("frame: Some(tick)", "frame: Some(fn(now) { tick(now) })").as_str(), "
  const page = await open();
  const color = (x, y) => page.evaluate(([x, y]) => {
    const canvas = document.querySelector('[aria-label=Picture] canvas, canvas'), by = canvas.width / canvas.getBoundingClientRect().width;
    return [...canvas.getContext('2d').getImageData(x * by, y * by, 1, 1).data].join();
  }, [x, y]);
  const drawn = async (x, y, wanted, what) => until(async () => await color(x, y) === wanted, what).catch(async (why) => { throw new Error(`${why.message}: ${await color(x, y)}`); });
  await drawn(5, 5, '255,0,0,255', 'later on top');
  await drawn(300, 5, '0,0,255,255', 'the first');
  await drawn(25, 40, '0,255,0,255', 'the line');
  await drawn(75, 45, '17,34,51,255', 'the path');
  await drawn(115, 45, '17,34,51,255', 'the oval');
  assert.equal(await color(101, 31), '0,0,0,0');
  await drawn(15, 110, '255,0,255,255', 'the part');
  await drawn(220, 110, '0,255,255,255', 'the spot');
  const inked = await page.evaluate(() => {
    const canvas = document.querySelector('canvas'), by = canvas.width / canvas.getBoundingClientRect().width, wide = canvas.width;
    const some = canvas.getContext('2d').getImageData(0, 62 * by, wide, 36 * by), xs = [];
    for (let at = 3; at < some.data.length; at += 4) if (some.data[at] > 100) xs.push(((at - 3) / 4) % wide / by);
    return [Math.min(...xs), Math.max(...xs), wide / by];
  });
  assert.ok(inked[2] - inked[1] < 6 && inked[0] > inked[2] - 80, `letters end at the right: ${inked}`);

  // It is wider at once, stretched, and then drawn again for its room.
  await page.setViewportSize({ width: 500, height: 600 });
  await until(async () => page.sent.filter((one) => one.Space).length > 1, 'the new room');
  await drawn(400, 5, '0,0,255,255', 'the narrow room');

  // A part travels to its new shape.
  await page.press('Go');
  await wait(400);
  assert.equal(await color(15, 110), '0,0,0,0');
  assert.equal(await color(125, 110), '0,0,0,0');
  await drawn(125, 110, '255,0,255,255', 'the part in its place');

  // Named, and pressed by hand and by keyboard.
  await page.shows('Picture', 'a part', 'a spot');
  const box = await page.evaluate(() => { const { left, top } = document.querySelector('canvas').getBoundingClientRect(); return { left, top }; });
  await page.mouse.click(box.left + 220, box.top + 115);
  await page.shows('pressed 1');
  await page.getByRole('button', { name: 'a spot' }).focus();
  await page.keyboard.press('Enter');
  await page.shows('pressed 2');
  assert.equal(await page.getByRole('img', { name: 'a part' }).count() + await page.getByText('a part').count() > 0, true);

  // Ticks: one at a time, with what happened since the last.
  assert.equal(page.sent.filter((one) => one.Ticked).length, 0);
  await page.press('Start');
  await until(() => page.sent.filter((one) => one.Ticked).length > 20, 'ticks');
  await page.keyboard.press('ArrowLeft');
  await page.keyboard.press('x');
  await page.shows('keys left x');
  const game = await page.box('Game');
  await page.mouse.move(game.left + 30, game.top + 20);
  await page.shows('at 30 20');
  const longest = Number((await page.read()).find((line) => line.startsWith('longest')).slice(8));
  assert.ok(longest > 0.004 && longest < 0.5, `${longest}`);
  // While the program does not answer, no more are sent. Windows has no way to stop one for a while.
  if (process.platform !== 'win32') {
    app.child.kill('SIGSTOP');
    await wait(100);
    const sent = page.sent.length;
    await wait(200);
    assert.ok(page.sent.length - sent <= 1, `${page.sent.length - sent}`);
    app.child.kill('SIGCONT');
    await until(() => page.sent.length > sent + 5, 'ticks again');
  }
  assert.deepEqual(page.troubles, []);
");
}

const SHELF: &str = "goal Try \"Try something.\"

app Try for Try
  state open: Option<Text> = None
  state fast: Bool = false

action show(name: Text) { open = Some(name) }

action close() { open = None }

const slowly: Trait = Moves(Timed(over: 1.seconds, curve: Linear))

view Front(app_now: Try) {
  match app_now.open {
    None => {
      Page(title: \"Shelf\", look: [Leaving([Fade(0)]), slowly]) {
        Row(gap: Small) {
          for name in [\"a\", \"b\"] keyed name {
            Tile(label: \"cover {name}\", press: show(name), look: [Same(\"cover-{name}\"), slowly, Width(80), Height(80), Fill(Panel)]) { Words(name) }
          }
          Tile(label: \"plain\", press: show(\"none\"), look: [Width(80), Height(80)]) { Words(\"plain\") }
        }
      }
    }
    Some(name) => {
      Page(title: \"Book\", back: Some(close()), look: [Entering([Shift(across: 60, down: 0)]), slowly]) {
        Words(\"about it\")
        Tile(label: \"big {name}\", press: close(), look: [Same(\"cover-{name}\"), slowly, Entering([Fade(0.5), Shift(across: 0, down: 500)]), Width(240), Height(240), Fill(Panel)]) { Words(\"big\") }
      }
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }
";

// @spec MOVE-041, MOVE-044, MOVE-045
#[test]
fn a_picture_grows_into_the_next_page() {
    driven(SHELF, "
  const page = await open();
  await wait(100);
  /** Presses, and gives where something is in the first pictures after it is there. */
  const first = (press, name) => page.evaluate(async ([press, name]) => {
    const find = (name) => [...document.querySelectorAll('.e')].find((node) => !node.closest('[data-leaving]') && node.getAttribute('aria-label') === name);
    const box = (node) => { const { left, top, width, height } = node.getBoundingClientRect(); return [left, top, width, height]; };
    const old = find(press), from = box(old);
    old.click();
    for (let at = 0; at < 200; at++) {
      await new Promise(requestAnimationFrame);
      const node = find(name);
      if (node) return { from, is: box(node), opacity: Number(getComputedStyle(node).opacity), hidden: !old.isConnected || getComputedStyle(old).visibility === 'hidden' };
    }
  }, [press, name]);
  const near = (one, other, off, what) => one.forEach((each, at) => assert.ok(Math.abs(each - other[at]) < off, `${what}: ${one} is not near ${other}`));

  // It starts where the small one was, though its page comes in from the side.
  const grown = await first('cover b', 'big b');
  near(grown.is, grown.from, 25, 'the start');
  assert.ok(grown.hidden, 'the small one is still seen');
  assert.ok(grown.opacity < 0.7, `the fade: ${grown.opacity}`);
  await wait(400);
  const half = await page.box('big b');
  assert.ok(half.width > 100 && half.width < 225, `half way it is ${half.width} wide`);
  await until(async () => Math.abs((await page.box('big b')).width - 240) < 0.1, 'the end');

  // Turned back on its way, the small one starts from where the big one was then.
  await page.press('big b');
  await until(async () => (await page.read()).includes('Shelf'));
  await until(async () => Math.abs((await page.box('cover b')).width - 80) < 0.1, 'the way back');
  await page.press('cover a');
  await until(async () => (await page.read()).includes('big a'));
  await wait(300);
  const back = await first('big a', 'cover a');
  assert.ok(back.from[2] > 90 && back.from[2] < 220, `it was not on its way: ${back.from}`);
  near(back.is, back.from, 25, 'the start of the way back');
  await until(async () => Math.abs((await page.box('cover a')).width - 80) < 0.1, 'the end of the way back');

  // Nothing with that name left, so this one only comes in.
  const alone = await first('plain', 'big none');
  assert.ok(Math.abs(alone.is[2] - 240) < 1, `it is ${alone.is[2]} wide`);
  assert.deepEqual(page.troubles, []);
");
    // Less motion: a fade, and nothing crosses the screen.
    driven(SHELF, "
  const page = await open(undefined, { reducedMotion: 'reduce' });
  await wait(100);
  await page.press('cover b');
  await until(async () => (await page.read()).includes('big b'));
  assert.ok(Math.abs((await page.box('big b')).width - 240) < 0.1);
");
}

const LONGER: &str = "goal Try \"Try something.\"

app Try for Try
  state n: Int = 0
  state calls: Bool = false

action more() { n += 1 }

action call() { calls = not calls }

action dropped(_: Drop) { n += 1 }

fn beat(again: Again) -> List<Trait> {
  [Stages(stages: [
    Stage(look: [Shift(across: 100, down: 0), Fade(0.5)], how: Timed(over: 0.4.seconds, curve: Linear)),
    Stage(look: [Shift(across: 0, down: 100)], how: Timed(over: 0.4.seconds, curve: Linear)),
  ], again)]
}

view Front(app_now: Try) {
  Page(title: \"Stories\") {
    Words(\"heading\", look: [Letter(Exactly(40)), Width(100), Stick(Top), Tied(to: \"Stories\", from: 100, end: 300, look: [Letter(Exactly(20)), Width(300)])])
    Words(\"by list\", look: [Stick(Top), Tied(to: \"List\", from: 0, end: 100, look: [Fade(0)])])
    Words(\"by card\", look: [Tied(to: \"card\", from: 0, end: 100, look: [Shift(across: 200, down: 0)])])
    Words(\"by nothing\", look: [Tied(to: \"Nobody\", from: 0, end: 100, look: [Fade(0)])])
    Scroll(label: Some(\"List\"), look: [Height(100)]) { Words(\"tall\", look: [Height(500)]) }
    Drag(label: \"card\", along: Across, drop: fn(let_go) { dropped(let_go) }, look: [Width(80)]) { Words(\"Card\") }
    Button(label: \"More\", press: more())
    Button(label: \"Call\", press: call())
    Words(\"n {app_now.n}\")
    if app_now.calls {
      Words(\"once\", look: beat(Once))
      Words(\"twice\", look: beat(Times(2)))
      Words(\"forever\", look: beat(Forever))
    }
    Words(\"long\", look: [Height(2000)])
  }
}

fn main(screen: Screen) { screen.run(Front) }
";

// @spec LONG-002, LONG-006, LONG-009
#[test]
fn a_look_follows_what_it_is_tied_to() {
    driven(LONGER, "
  const page = await open();
  const near = (one, other, off, what) => assert.ok(Math.abs(one - other) <= off, `${what}: ${one} is not near ${other}`);
  const heading = async () => { const [size, wide] = await page.look('heading', 'fontSize', 'width'); return [parseFloat(size), parseFloat(wide)]; };
  const scrolled = async (to, wanted) => {
    await page.evaluate((to) => scrollTo(0, to), to);
    await until(async () => { const now = await heading(); return Math.abs(now[0] - wanted[0]) < 0.2 && Math.abs(now[1] - wanted[1]) < 2; }, `at ${to}`).catch(async (why) => { throw new Error(`${why.message} ${await heading()}`); });
  };
  const sent = page.sent.length;
  // The heading's size changes the room above what is read, and the browser leaves the page there.
  assert.equal(await page.evaluate(() => getComputedStyle(document.documentElement).overflowAnchor), 'none');
  await scrolled(0, [40, 100]);
  await scrolled(100, [40, 100]);
  await scrolled(200, [30, 200]);
  await scrolled(1000, [20, 300]);
  await scrolled(150, [35, 150]);
  await scrolled(0, [40, 100]);

  const list = (to) => page.of('List', (node, to) => (node.scrollTop = to), to);
  await list(25);
  await until(async () => Math.abs(Number(await page.look('by list', 'opacity')) - 0.75) < 0.01, 'by the list');
  assert.equal(await page.look('by nothing', 'opacity'), '1');
  assert.equal(page.sent.length, sent, 'the program was asked');
  // A new picture of the program leaves it where it is.
  await page.press('More');
  await page.shows('n 1');
  near(Number(await page.look('by list', 'opacity')), 0.75, 0.01, 'after an answer');

  // A drag, on its way, and back when let go.
  const card = await page.box('card');
  await page.mouse.move(card.left + 10, card.top + 5);
  await page.mouse.down();
  await page.mouse.move(card.left + 30, card.top + 5);
  await page.mouse.move(card.left + 60, card.top + 5);
  await until(async () => (await page.look('by card', 'translate')) === '100px', 'half pulled');
  await page.mouse.up();
  await page.shows('n 2');
  await until(async () => parseFloat(await page.look('by card', 'translate')) < 1 || (await page.look('by card', 'translate')) === 'none', 'back');

  // Less motion: one or the other.
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await scrolled(190, [40, 100]);
  await scrolled(210, [20, 300]);
  assert.deepEqual(page.troubles, []);
");
}

// @spec LONG-004, LONG-005, LONG-006
#[test]
fn stages_come_in_turn() {
    driven(LONGER, "
  const page = await open();
  const at = async (name) => {
    const [place, faint] = await page.look(name, 'translate', 'opacity');
    const [x, y] = place === 'none' ? [0, 0] : place.split(' ').map(parseFloat);
    return [x, y || 0, Number(faint)];
  };
  const near = (one, other, what) => one.forEach((each, i) => assert.ok(Math.abs(each - other[i]) <= (i < 2 ? 30 : 0.15), `${what}: ${one} is not near ${other}`));
  /** Follows all three from their first picture, for some time. */
  const film = (name) => page.evaluate(async (name) => {
    const find = () => [...document.querySelectorAll('.e')].find((node) => node.textContent === name);
    [...document.querySelectorAll('button')].find((node) => node.textContent === 'Call').click();
    while (!find()) await new Promise(requestAnimationFrame);
    const from = performance.now(), seen = [];
    while (performance.now() - from < 2100) {
      const { translate, opacity } = getComputedStyle(find());
      const [x, y] = translate === 'none' ? [0, 0] : translate.split(' ').map(parseFloat);
      seen.push([performance.now() - from, x, y || 0, Number(opacity)]);
      await new Promise(requestAnimationFrame);
    }
    return seen;
  }, name);
  const then = (seen, time) => seen.reduce((best, one) => (Math.abs(one[0] - time) < Math.abs(best[0] - time) ? one : best)).slice(1);
  const sent = page.sent.length;
  const once = await film('once');
  near(then(once, 200), [50, 0, 0.75], 'half of the first');
  near(then(once, 390), [100, 0, 0.5], 'the first');
  near(then(once, 600), [50, 50, 0.75], 'half of the second');
  near(then(once, 1400), [0, 100, 1], 'once is over');
  assert.equal(page.sent.length, sent + 1, 'the program was asked');
  await page.press('Call');
  await until(async () => !(await page.read()).includes('once'));
  const twice = await film('twice');
  near(then(twice, 1000), [50, 50, 0.75], 'the first again, from the last');
  near(then(twice, 1190), [100, 0, 0.5], 'the first again');
  near(then(twice, 2000), [0, 100, 1], 'twice is over');
  // The third goes on, also when the program changes something else.
  const run = () => page.of('forever', (node) => node.element.staged.key + (node.mark ??= 'mine'));
  const before = await run();
  const moved = async () => { const now = await at('forever'); await wait(100); const later = await at('forever'); return now.join() !== later.join(); };
  assert.ok(await moved(), 'still going');
  await page.press('More');
  await page.shows('n 1');
  assert.equal(await run(), before);
  assert.ok(await moved(), 'still going after an answer');

  // Less motion: the end at once, and one that never ends does not begin.
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await until(async () => (await at('forever')).join() === '0,0,1', 'forever rests');
  assert.equal((await at('once')).join(), '0,100,1');
  assert.deepEqual(page.troubles, []);
");
}
