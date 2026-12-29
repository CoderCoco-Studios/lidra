// Runs JavaScript libraries for a program written in Lidra. Messages are lines of
// JSON: calls come in on file 3, and answers go out on file 4. While a library waits
// for a function of the program, calls and that function's value come in on file 5.
import { AsyncLocalStorage } from 'node:async_hooks';
import fs from 'node:fs';
import net from 'node:net';

const [born, libraries] = [Number(process.argv[2]), JSON.parse(process.argv[3])];
const base64 = (it) => Buffer.from(it.buffer, it.byteOffset, it.byteLength).toString('base64');
const bytesOf = (it) => new Uint8Array(Buffer.from(it, 'base64'));

// @spec JS-014
// What a library prints is not the program's own output.
Object.defineProperty(process, 'stdout', { get: () => process.stderr });
console.log = console.info = console.debug = console.error;

// ---- Functions of the program ----

/** The calls that run now, and which of them the code that runs now belongs to. */
const running = new Set();
const whose = new AsyncLocalStorage();

const lent = new FinalizationRegistry((number) => say(`${number} un`));
const given = new Map();
let asked = 0;
let heard = '';

// @spec IMP-030, IMP-032, IMP-033, JS-012
/** A function that has the program run one of its own, and waits for the value. */
function calling([number, takes]) {
  const it = (...args) => {
    const call = running.has(whose.getStore()) ? whose.getStore() : [...running].at(-1);
    if (call === undefined) throw new Error("no call to a library is running, so the program's function cannot run");
    const own = ++asked;
    const sent = [...takes].map((take, at) => written(take === 'h' ? hold(args[at]) : args[at]));
    say(`${call} fn ${own} ${number} ${sent.join('\t')}`);
    while (!given.has(own)) hear();
    const { value, lost, said, error } = given.get(own);
    given.delete(own);
    if (error) throw error;
    if (lost) throw Object.assign(new LidraError(said), { call, lost });
    return value;
  };
  lent.register(it, number);
  return Object.defineProperty(it, 'length', { value: takes.length });
}

const room = Buffer.alloc(65536);
let start = [];

/** Takes what comes next on file 5, where calls of the program come while it runs a function. */
function hear() {
  const size = fs.readSync(5, room);
  if (!size) process.exit();
  const bytes = room.subarray(0, size);
  const end = bytes.lastIndexOf(10) + 1;
  const whole = end && Buffer.concat([...start, bytes.subarray(0, end)]).toString();
  if (end) start = [];
  if (end < size) start.push(Buffer.from(bytes.subarray(end)));
  if (end) whole.split('\n').forEach((line) => line && take(line));
}

// ---- Libraries ----

const loaded = new Map();
const modules = new Map();
const failures = new Map();
let settled = false;

function load(library) {
  if (!loaded.has(library)) loaded.set(library, import(library).then((module) => modules.set(library, module), (error) => failures.set(library, error)));
  return loaded.get(library);
}

/** A library, which is there at once if it has been loaded. */
async function loading(library) {
  await load(library);
  return atOnce(library);
}

function atOnce(library) {
  if (failures.has(library)) throw failures.get(library);
  return modules.get(library);
}

// ---- Calls ----

function say(line) {
  const bytes = Buffer.from(line + '\n');
  for (let at = 0; at < bytes.length; ) at += fs.writeSync(4, bytes, at);
}

// @spec JS-011
async function work({ id, inside, lib, name, how, exact, on, args, unsure }) {
  running.add(id);
  try {
    if (how === 'read') return running.delete(id), say(`${id} ok ${written(on)}`);
    // A function of the program may call any of them, and then nothing can be waited for.
    if (!settled && args.some((it) => typeof it === 'function')) await everything;
    const module = on === null ? (atOnce(lib) ?? (await loading(lib))) : null;
    let answer = doing({ lib, name, how, exact, on, args }, module);
    if (typeof answer?.then === 'function') {
      if (inside) throw later(name);
      answer = await answer;
    }
    running.delete(id);
    if (unsure && process.env.LIDRA_SAW) say(`0 saw ${lib}\t${name}\t${kindOf(answer)}`);
    say(`${id} ok ${written(how === 'call' ? answer : hold(answer, how === 'any'))}`);
  } catch (error) {
    running.delete(id);
    const own = error instanceof LidraError && error.call === id ? `me ${error.lost}` : 'no';
    say(`${id} ${own} ${JSON.stringify(fault(error, lib))}`);
  }
}

function take(line) {
  let message;
  try {
    message = read(line);
  } catch (error) {
    // A value that is gone cannot be read, nor a number that does not fit.
    const { id, back } = JSON.parse(line);
    if (back) given.set(back, { error });
    else say(`${id} no ${JSON.stringify(fault(error, ''))}`);
    return;
  }
  if (message.drop) letGo(message);
  else if (message.back) given.set(message.back, message);
  else whose.run(message.id, work, message);
}

let part = [];
const calls = new net.Socket({ fd: 3, readable: true, writable: false });
calls.setEncoding('utf8');
calls.on('data', (text) => {
  const lines = text.split('\n');
  part.push(lines[0]);
  if (lines.length === 1) return;
  const last = lines.pop();
  lines[0] = part.join('');
  part = last ? [last] : [];
  lines.forEach(take);
});
calls.on('end', () => process.exit());

const everything = Promise.all(libraries.map(load)).then(() => (settled = true));
