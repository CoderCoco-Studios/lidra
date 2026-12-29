// What runs JavaScript libraries for a program written in Lidra, in Node (`helper.mjs`) and
// in a web page (`../wasm/libraries.js`), which follow this. They have the number of this
// start, `born`, and turn bytes into base64 and back: `base64` and `bytesOf`.

// ---- Values ----

const plain = (name) => name.replaceAll('_', '').toLowerCase();

const held = new Map();
const numbers = new Map();
let next = 1;

/** Keeps a value for the program. `any` may be one that has no identity, such as a text. */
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

// @spec LIB-004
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

// @spec TYPE-040
/** Refuses a whole number that JavaScript would round. A Float is written with a point. */
function exactly(key, value, { source } = {}) {
  if (typeof value === 'number' && !Number.isSafeInteger(value) && /^-?\d+$/.test(source) && BigInt(source) !== BigInt(value)) {
    throw new RangeError(`${source} does not fit a JavaScript number, which is exact up to ${Number.MAX_SAFE_INTEGER}`);
  }
  return reading(key, value);
}

const isLong = /\d{16}/;

/** What a line of JSON holds. */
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

/** A value as JSON. */
const written = (value) => JSON.stringify(value, writing) ?? 'null';

// @spec IMP-031
class LidraError extends Error {
  name = 'LidraError';
}

// ---- Libraries ----

const has = (thing, name) => thing !== null && thing !== undefined && name in Object(thing);

/** Finds a member by its name, or by the name that Lidra writes for it. */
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

/** What owns the thing a call names, and its name there. */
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

// ---- What tests saw ----

// @spec TYPING-030
/** What a value is, in Lidra's words. */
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

// ---- Calls ----

/** Does what a call asks for, and gives what comes of it. */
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
/** The same as a text without halves of letters, so that the program can say it. */
const readable = (it) => String(it).toWellFormed();
const whole = 'access everything "why this program trusts it"';

// @spec ERR-041, ERR-045, JS-021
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

