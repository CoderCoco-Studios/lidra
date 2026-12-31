const plain = (name) => name.replaceAll('_', '').toLowerCase();
const held = new Map();
const numbers = new Map();
let next = 1;
function hold(value, any) {
const alone = value === null || (typeof value !== 'object' && typeof value !== 'function');
if (alone && any) return held.set(next, { value, count: 1 }), [next++, born];
if (value === null || value === undefined) return null;
if (alone) throw new TypeError(`it gave ${typeof value}, which cannot be held`);
let number = numbers.get(value);
if (!number) numbers.set(value, (number = next++));
const known = held.get(number);
if (known) known.count++;
else held.set(number, { value, count: 1 });
return [number, born];
}
class Restarted extends Error {
name = 'LibraryRestarted';
}
function holding([number, of]) {
if (of !== born || !held.has(number)) throw new Restarted('the library has restarted since this was made, so it is gone');
return held.get(number).value;
}
const marks = {
$bytes: (it) => bytesOf(it),
$time: (it) => new Date(it),
$float: Number,
$held: holding,
$call: calling,
$none: () => undefined,
};
function reading(key, value) {
if (value === null || typeof value !== 'object' || Array.isArray(value)) return value;
const [mark, more] = Object.keys(value);
return more === undefined && Object.hasOwn(marks, mark) ? marks[mark](value[mark]) : value;
}
function exactly(key, value, { source } = {}) {
if (typeof value === 'number' && !Number.isSafeInteger(value) && /^-?\d+$/.test(source) && BigInt(source) !== BigInt(value)) {
throw new RangeError(`${source} does not fit a JavaScript number, which is exact up to ${Number.MAX_SAFE_INTEGER}`);
}
return reading(key, value);
}
const isLong = /\d{16}/;
const read = (line) => (isLong.test(line) ? JSON.parse(line, exactly) : line.includes('"$') ? JSON.parse(line, reading) : JSON.parse(line));
function writing(key, value) {
const it = this[key];
if (typeof it === 'number' && !Number.isFinite(it)) return { $float: String(it) };
if (Object.is(it, -0)) return JSON.rawJSON('-0');
if (typeof it === 'bigint') return JSON.rawJSON(String(it));
if (typeof it !== 'object' || it === null) return value;
if (it instanceof Uint8Array) return base64(it);
if (it instanceof ArrayBuffer) return base64(new Uint8Array(it));
if (it instanceof Set) return [...it];
if (it instanceof Map) return Object.fromEntries(it);
return value;
}
const written = (value) => JSON.stringify(value, writing) ?? 'null';
class LidraError extends Error {
name = 'LidraError';
}
const has = (thing, name) => thing !== null && thing !== undefined && name in Object(thing);
function member(thing, name, exact) {
if (has(thing, name)) return name;
if (exact || thing === null || thing === undefined) return undefined;
const wanted = plain(name);
for (let at = Object(thing); at && at !== Object.prototype && at !== Function.prototype; at = Object.getPrototypeOf(at)) {
const found = Object.getOwnPropertyNames(at).find((other) => plain(other) === wanted);
if (found) return found;
}
return undefined;
}
function find(module, library, name, exact) {
const parts = exact ? name.split('.') : [name];
for (const start of [module, module.default]) {
let owner = start;
let last = member(owner, parts[0], exact);
for (const part of parts.slice(1)) {
if (last === undefined) break;
owner = owner[last];
last = member(owner, part, exact);
}
if (last !== undefined) return [owner, last];
}
const itself = module.default;
const own = library.split('/').pop().replace(/[^a-zA-Z0-9]/g, '');
if (typeof itself === 'function' && [itself.name, own].some((known) => plain(known) === plain(name))) return [module, 'default'];
throw new ReferenceError(`${library} has nothing called ${name}`);
}
function kindOf(it, deep = 0) {
if (it === null || it === undefined) return 'None';
if (typeof it === 'number') return Number.isSafeInteger(it) ? 'Int' : 'Float';
const plain = { string: 'Text', boolean: 'Bool', bigint: 'Int', function: 'a function' }[typeof it];
if (plain) return plain;
if (it instanceof Uint8Array || it instanceof ArrayBuffer) return 'Bytes';
if (it instanceof Date) return 'Time';
if (Array.isArray(it) || it instanceof Set) return `List<${[...new Set([...it].slice(0, 20).map((one) => kindOf(one, deep + 1)))].join(' or ') || 'nothing'}>`;
const made = Object.getPrototypeOf(it);
if (made && made !== Object.prototype) return `something of its own, ${it.constructor?.name || 'without a name'}`;
if (deep > 1) return 'an object';
return `{ ${Object.keys(it).slice(0, 12).map((name) => `${name}: ${kindOf(it[name], deep + 1)}`).join(', ')} }`;
}
function doing({ lib, name, how, exact, on, args }, module) {
const [owner, last] = on === null ? find(module, lib, name, exact) : [on, member(on, name, exact)];
if (last === undefined) throw new ReferenceError(`${lib} has nothing called ${name} on this`);
const it = owner[last];
return how === 'new' ? new it(...args) : typeof it === 'function' ? owner[last](...args) : it;
}
const later = (name) => new Error(`${name} gives its answer later, and a function given to a library cannot wait for that`);
const refused = {
FileSystemRead: ['reach files', 'access Files'],
FileSystemWrite: ['reach files', 'access Files'],
ChildProcess: ['run programs', 'access Programs'],
Net: ['reach the network', 'access Network'],
};
const readable = (it) => String(it).toWellFormed();
const whole = 'access everything "why this program trusts it"';
function fault(error, library) {
if (error === null || typeof error !== 'object') return { name: '', code: '', said: readable(error), trace: '', about: readable(error), kinds: '' };
let said = String(error.message ?? error);
if (error.code === 'ERR_ACCESS_DENIED' || error.code === 'ERR_DLOPEN_DISABLED') {
const [what, line] = refused[error.permission] ?? [error.code === 'ERR_DLOPEN_DISABLED' ? 'run native code' : 'do this', whole];
said = `${library} may not ${what} here. Its import needs: ${line}`;
}
return { name: String(error.name ?? ''), code: String(error.code ?? ''), said: readable(said), trace: readable(error.stack ?? ''), about: readable(error.path ?? said), kinds: '' };
}
function letGo({ drop, free }) {
const known = held.get(drop);
if (!known || --known.count) return;
held.delete(drop);
numbers.delete(known.value);
try {
if (free) known.value[member(known.value, free, false)]();
} catch (error) {
console.error(error);
}
}
const base64 = (it) => {
if (it.toBase64) return it.toBase64();
let letters = '';
for (let at = 0; at < it.length; at += 8192) letters += String.fromCharCode(...it.subarray(at, at + 8192));
return btoa(letters);
};
const bytesOf = (it) => (Uint8Array.fromBase64 ? Uint8Array.fromBase64(it) : Uint8Array.from(atob(it), (letter) => letter.charCodeAt(0)));
import { access, load } from './packages.js';
import { CannotWait } from './turns.js';
const born = 1;
const refuse = () => {
throw Object.assign(new Error('the network is refused'), { code: 'ERR_ACCESS_DENIED', permission: 'Net' });
};
const put = (on, name, value) => name in on && Object.defineProperty(on, name, { value, configurable: true, writable: true });
if (!access.some((kind) => kind === 'Network' || kind === 'everything')) {
put(globalThis, 'fetch', async () => refuse());
for (const name of ['XMLHttpRequest', 'WebSocket', 'WebSocketStream', 'EventSource', 'WebTransport']) put(globalThis, name, function () { refuse(); });
for (const name of ['Worker', 'SharedWorker', 'importScripts', 'FontFace']) put(globalThis, name);
}
for (const name of ['indexedDB', 'caches', 'cookieStore', 'webkitRequestFileSystem', 'webkitRequestFileSystemSync', 'postMessage', 'close']) put(globalThis, name);
if (globalThis.navigator) for (const name of ['storage', 'serviceWorker', 'locks']) put(navigator, name);
const nodes = ['process', 'Buffer', 'global', 'require', 'module', 'exports', '__dirname', '__filename', 'setImmediate', 'clearImmediate'];
const pages = ['document', 'window', 'localStorage', 'sessionStorage', 'history', 'screen', 'parent', 'alert', 'getComputedStyle', 'matchMedia', 'customElements', 'DOMParser', 'XMLSerializer', 'Image', 'Audio', 'Element', 'Node', 'ShadowRoot', 'MutationObserver', 'ResizeObserver', 'IntersectionObserver'];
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
const modules = new Map();
export const failures = new Map();
export async function loading(library) {
try {
modules.set(library, await load[library]());
} catch (error) {
failures.set(library, error);
}
return !failures.has(library);
}
export function why(library) {
const what = lacks(failures.get(library));
return what ? `needs ${what}` : `cannot start in a page: ${String(failures.get(library)?.message ?? failures.get(library)).split('\n')[0]}`;
}
function atOnce(library) {
if (failures.has(library)) throw failures.get(library);
return modules.get(library);
}
const [WELL, NOT_YET, NOWHERE, BADLY, OWN] = [0, 1, 2, 3, 4];
let turns;
const running = new Set();
const waits = new Map();
let now;
const gone = [];
const lent = new FinalizationRegistry((number) => gone.push(number));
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
function lend(call, number, given) {
const run = () => {
try {
turns.exports.lidra_lent(call.id, number, turns.hand(given));
} catch (why) {
turns.exports.lidra_unlent();
if (why instanceof CannotWait || why instanceof (WebAssembly.SuspendError ?? CannotWait)) throw new Error(`a function given to ${call.lib} would have to wait, and in a web page it cannot`);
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