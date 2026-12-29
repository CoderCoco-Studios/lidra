// Runs JavaScript libraries in a web page, in the worker that the program runs in. This
// follows `../library/shared.mjs`. `web.c` has the program's half.
// docs/intent/webjs/webjs-design.md
import { access, load } from './packages.js';
import { CannotWait } from './turns.js';

const born = 1;

// ---- Holding libraries back ----

// @spec WEBJS-020
const refuse = () => {
  throw Object.assign(new Error('the network is refused'), { code: 'ERR_ACCESS_DENIED', permission: 'Net' });
};
const put = (on, name, value) => name in on && Object.defineProperty(on, name, { value, configurable: true, writable: true });
if (!access.some((kind) => kind === 'Network' || kind === 'everything')) {
  put(globalThis, 'fetch', async () => refuse());
  for (const name of ['XMLHttpRequest', 'WebSocket', 'WebSocketStream', 'EventSource', 'WebTransport']) put(globalThis, name, function () { refuse(); });
  for (const name of ['Worker', 'SharedWorker', 'importScripts', 'FontFace']) put(globalThis, name);
}
// What the browser keeps is the program's, and so is the line to the page.
for (const name of ['indexedDB', 'caches', 'cookieStore', 'webkitRequestFileSystem', 'webkitRequestFileSystemSync', 'postMessage', 'close']) put(globalThis, name);
if (globalThis.navigator) for (const name of ['storage', 'serviceWorker', 'locks']) put(navigator, name);

// ---- What is not there ----

const nodes = ['process', 'Buffer', 'global', 'require', 'module', 'exports', '__dirname', '__filename', 'setImmediate', 'clearImmediate'];
const pages = ['document', 'window', 'localStorage', 'sessionStorage', 'history', 'screen', 'parent', 'alert', 'getComputedStyle', 'matchMedia', 'customElements', 'DOMParser', 'XMLSerializer', 'Image', 'Audio', 'Element', 'Node', 'ShadowRoot', 'MutationObserver', 'ResizeObserver', 'IntersectionObserver'];

// @spec WEBJS-002, WEBJS-004
/** What an error says is missing here, if that is why. */
function lacks(error) {
  const said = String(error?.message ?? error);
  const module = /^Dynamic require of "(?:node:)?(.+)" is not supported$/.exec(said)?.[1];
  if (module) return `Node's ${module}`;
  const name = error instanceof ReferenceError && /^(?:Can't find variable: )?([\w$]+)(?: is not defined)?$/.exec(said)?.[1];
  if (nodes.includes(name)) return `Node's ${name}`;
  if (pages.includes(name) || /^(HTML|SVG)\w*Element$/.test(name)) return `the page's ${name}`;
}

function wrong(error, library) {
  const made = fault(error, library);
  const what = lacks(error);
  if (what) made.said = `${library} needs ${what}, ${what.startsWith('Node') ? 'which a web page does not have' : 'and libraries run beside the page'}`;
  return JSON.stringify(made);
}

// ---- Libraries ----

const modules = new Map();
export const failures = new Map();

/** Loads a library, and gives whether it could start. */
export async function loading(library) {
  try {
    modules.set(library, await load[library]());
  } catch (error) {
    failures.set(library, error);
  }
  return !failures.has(library);
}

/** Why a library does not start here, in a few words that follow its name. */
export function why(library) {
  const what = lacks(failures.get(library));
  return what ? `needs ${what}` : `cannot start in a page: ${String(failures.get(library)?.message ?? failures.get(library)).split('\n')[0]}`;
}

function atOnce(library) {
  if (failures.has(library)) throw failures.get(library);
  return modules.get(library);
}

// ---- Calls ----

// How a call went, as `far_ask` in `web.c` reads it.
const [WELL, NOT_YET, NOWHERE, BADLY, OWN] = [0, 1, 2, 3, 4];

let turns;
/** The calls that are not over, the ones among them that wait, by their numbers, and the
    one whose library runs at this moment. */
const running = new Set();
const waits = new Map();
let now;

/** The functions of the program that no library has any more. */
const gone = [];
const lent = new FinalizationRegistry((number) => gone.push(number));

// @spec WEBJS-010
/** A function that has the program run one of its own at once. */
function calling([number, takes]) {
  const lender = now;
  const it = (...args) => {
    const call = now ?? (running.has(lender) ? lender : [...running].at(-1));
    if (!call) throw new Error("no call to a library is running, so the program's function cannot run");
    const { value, lost, said } = lend(call, number, [...takes].map((take, at) => written(take === 'h' ? hold(args[at]) : args[at])).join('\t'));
    if (lost) throw Object.assign(new LidraError(said), { call, lost });
    return value;
  };
  lent.register(it, number);
  return Object.defineProperty(it, 'length', { value: takes.length });
}

let back;

// @spec WEBJS-012
function lend(call, number, given) {
  const run = () => {
    try {
      turns.exports.lidra_lent(call.id, number, turns.hand(given));
    } catch (why) {
      turns.exports.lidra_unlent();
      // Some engines look first at whether a library stands between, and say so by themselves.
      if (why instanceof CannotWait || why instanceof (WebAssembly.SuspendError ?? CannotWait)) throw new Error(`a function given to ${call.lib} would have to wait, and in a web page it cannot`);
      // The program ends, or this task does, whatever the library makes of it.
      call.ends = { why };
      call.wake?.();
      throw why;
    }
  };
  if (now) turns.nested(run);
  else {
    now = call;
    try {
      turns.of(call.kept, run);
    } finally {
      now = undefined;
    }
  }
  return read(back);
}

function well(call, answer) {
  try {
    turns.hand(written(call.how === 'call' || call.how === 'read' ? answer : hold(answer, call.how === 'any')));
    return WELL;
  } catch (error) {
    return badly(call, error);
  }
}

function badly(call, error) {
  turns.hand(wrong(error, call.lib));
  return error instanceof LidraError && error.call === call ? OWN + error.lost : BADLY;
}

/** Starts a call, which is over at once unless it gives a promise. */
function begin(call, line) {
  const outer = now;
  now = call;
  running.add(call);
  try {
    call.lib = '';
    const { inside, lib, name, how, exact, on, args } = read(line);
    Object.assign(call, { lib, how });
    if (how === 'read') return well(call, on);
    if (!load[lib]) return NOWHERE;
    const answer = doing({ lib, name, how, exact, on, args }, on === null ? atOnce(lib) : null);
    if (typeof answer?.then !== 'function') return well(call, answer);
    if (inside) throw later(name);
    // @spec WEBJS-011
    call.over = Promise.race([Promise.resolve(answer).then((it) => () => well(call, it), (error) => () => badly(call, error)), new Promise((go) => (call.wake = go))]);
    waits.set(call.id, call);
    return NOT_YET;
  } catch (error) {
    return badly(call, error);
  } finally {
    now = outer;
    if (!waits.has(call.id)) running.delete(call);
  }
}

function forget(id) {
  running.delete(waits.get(id));
  waits.delete(id);
}

function ending(call) {
  if (!call.ends) return;
  forget(call.id);
  throw call.ends.why;
}

/** What the program finds under `lidra` to call libraries, once they are loaded. */
export async function libraries(of) {
  turns = of;
  await Promise.all(Object.keys(load).map(loading));
  return {
    call(id, at, size) {
      const call = { id };
      const how = begin(call, turns.text(at, size));
      ending(call);
      return how;
    },
    later: turns.waiting(async (id, most) => {
      const call = waits.get(id);
      call.kept = turns.kept;
      let late;
      const over = await (most < 0 ? call.over : Promise.race([call.over, new Promise((go) => (late = setTimeout(go, most, 'late')))]));
      clearTimeout(late);
      if (over === 'late') return NOT_YET;
      return () => {
        ending(call);
        forget(id);
        return over();
      };
    }),
    forget,
    back: (at, size) => void (back = turns.text(at, size)),
    gone: () => gone.pop() ?? 0,
    drop: (number, at, size) => letGo({ drop: number, free: turns.text(at, size) }),
  };
}
