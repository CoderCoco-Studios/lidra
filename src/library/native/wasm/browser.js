// Runs JavaScript libraries on the page itself, for the program that the page shows. This
// follows `../library/shared.mjs`. `../runtime/browser.c` has the program's half.
// docs/intent/webjs/webjs-design.md
import { load } from './on_page.js';

/** The number that the program knows this visit by, and what sends to it. */
let born;
let send;

// ---- Functions of the program ----

const lent = new FinalizationRegistry((number) => send(`!${number} un`));

// @spec WEBJS-033
/** A function that tells the program what happened, and gives nothing back. */
function calling([number, takes]) {
  const it = (...args) => send(`!${number} at ${[...takes].map((take, at) => written(take === 'h' ? hold(args[at]) : args[at])).join('\t')}`);
  lent.register(it, number);
  return Object.defineProperty(it, 'length', { value: takes.length });
}

// ---- Libraries ----

const modules = new Map();

// @spec WEBJS-031
/** What the browser itself has under a name such as `navigator.clipboard`. */
function own(library) {
  let found = globalThis;
  for (const part of library.slice('browser:'.length).split('.')) {
    found = found?.[part];
    if (found === undefined || found === null) throw new ReferenceError(`this browser has no ${library.slice('browser:'.length)}`);
  }
  return found;
}

function module(library) {
  if (library.startsWith('browser:')) return own(library);
  if (!modules.has(library)) modules.set(library, load[library]());
  return modules.get(library);
}

// ---- Calls ----

/** The calls that nobody waits for any more. */
const forgotten = new Set();

// @spec WEBJS-030, WEBJS-032
async function work({ call, lib, name, how, exact, on, args }) {
  const say = (word, make) => forgotten.delete(call) || send(`!${call} ${word} ${make()}`);
  try {
    if (how === 'read') return say('ok', () => written(on));
    let from = on === null ? module(lib) : null;
    // What needs a press works only while the browser still counts it, so nothing waits in vain.
    if (typeof from?.then === 'function' && modules.has(lib)) from = await from;
    let answer = doing({ lib, name, how, exact, on, args }, from);
    if (typeof answer?.then === 'function') answer = await answer;
    say('ok', () => written(how === 'call' ? answer : hold(answer, how === 'any')));
  } catch (error) {
    say('no', () => JSON.stringify(fault(error, lib)));
  }
}

/** Takes a line of the program's. */
export function take(line, to) {
  send = to;
  let message;
  try {
    born = JSON.parse(line).born ?? born;
    message = read(line);
  } catch (error) {
    // Only a value that is gone cannot be read.
    send(`!${JSON.parse(line).call} no ${JSON.stringify(fault(error, ''))}`);
    return;
  }
  if (message.drop) letGo(message);
  else if (message.forget) forgotten.add(message.forget);
  else work(message);
}

// They start before they are asked for something.
Object.keys(load).forEach((library) => module(library).catch(() => {}));
