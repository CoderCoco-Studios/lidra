//! Tabs, choices, days and kinds of field in a real browser: docs/intent/pickers.

mod common;
#[path = "page/driven.rs"]
mod driven;
use common::*;
use driven::*;

// @spec PICK-002, PICK-003, PICK-007
#[test]
fn each_is_used_as_a_browser_has_it() {
    let folder = Folder::with("task.lid", include_str!("pickers/task.lid"));
    folder.write("red.png", sample("red.png"));
    driven_in(
        &folder,
        "task",
        "const page = await open();
await page.shows('Tasks: chosen', 'Settings', 'Account', 'Repeat: Never', 'Due:');

// Tabs are a tab list to a screen reader, and the arrows go through them.
assert.equal(await page.getByRole('tab', { selected: true }).textContent(), 'Tasks');
await page.getByRole('tabpanel', { name: 'Tasks' }).waitFor();
await page.getByRole('tab', { name: 'Tasks' }).focus();
await page.keyboard.press('ArrowRight');
await page.shows('Settings: chosen', 'Nothing to set');
await page.keyboard.press('ArrowLeft');
await page.shows('Tasks: chosen');

await page.getByLabel('Repeat').selectOption('Daily');
await page.shows('Repeat: Daily');
assert.deepEqual(page.sent.at(-1), { Chose: { element: page.sent.at(-1).Chose.element, value: 'Daily' } });

// A day typed part by part reaches the program once it is whole, and one that it refuses is put back.
await page.getByLabel('Due').focus();
await page.keyboard.type('12262026');
assert.equal(page.sent.filter((one) => one.Chose?.value.startsWith('0')).length, 0);
await page.keyboard.press('Enter');
await page.shows('Due: 2026-12-26');
await page.getByLabel('Due').fill('2020-01-01');
await page.keyboard.press('Tab');
await until(async () => (await page.getByLabel('Due').inputValue()) === '2026-12-26', 'the day that the program keeps');
// The next day that it takes stays.
await page.getByLabel('Due').fill('2027-03-04');
await page.keyboard.press('Tab');
await page.shows('Due: 2027-03-04');
assert.equal(await page.getByLabel('Due').inputValue(), '2027-03-04');

// What a password holds is never read out.
await page.press('Account');
const word = page.getByLabel('Password');
assert.equal(await word.getAttribute('type'), 'password');
await word.fill('tulip');
await page.keyboard.press('Enter');
await page.shows('Password: hidden', 'Entered: tulip');
assert.equal(await page.getByLabel('Mail').getAttribute('inputmode'), 'email');
await until(() => page.evaluate(() => document.querySelector('[role=tab] img').naturalWidth > 0), 'the picture on the tab');

// On a narrow page the tabs are a row at the top, and on a roomy one they stand at the side.
const places = () => page.evaluate(() => [...document.querySelectorAll('[role=tab]')].slice(0, 2).map((one) => one.getBoundingClientRect()).map(({ x, y }) => [Math.round(x), Math.round(y)]));
let [one, two] = await places();
assert.ok(one[1] === two[1] && one[0] < two[0]);
await page.setViewportSize({ width: 1100, height: 700 });
await until(async () => { [one, two] = await places(); return one[0] === two[0] && one[1] < two[1]; }, 'tabs at the side');
assert.deepEqual(page.troubles, []);
",
    );
}
