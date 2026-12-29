// Runs a Lidra program beside its page, so that the page answers while the program works.
// docs/intent/wasm/wasm-design.md

import { Ended, Turns } from './turns.js';
import { Files } from './files.js';
import { zone } from './zones.js';

// Libraries may not have all of these, and find them gone.
const { fetch, WebSocket, postMessage } = globalThis;
const { storage } = navigator;

const turns = new Turns();
const home = location.pathname.slice(0, location.pathname.lastIndexOf('/') + 1);

// ---- The page ----

const came = [];
let wants;
addEventListener('message', ({ data }) => {
  came.push(data);
  wants?.();
});

const page = {
  open: (name, size, allows, many) => postMessage({ open: turns.text(allows, many) }),
  show: (at, size) => postMessage({ show: turns.text(at, size) }),
  next: turns.waiting(async () => {
    while (!came.length) await new Promise((go) => (wants = go));
    const next = came.shift();
    return () => turns.hand(next);
  }),
};

// ---- The network ----

// @spec WASM-024, WASM-027
const lines = new Map();
let last = 0;

function begin(steps, more = {}) {
  lines.set(++last, { steps, ...more });
  return last;
}

const [HEAD, PART, DONE, FAILED] = [1, 2, 3, 4];

async function* answer(where, how, stays) {
  try {
    const came = await fetch(where, how);
    yield [HEAD, `${came.status}\n${[...came.headers].map(([name, value]) => `${name}\n${value}\n`).join('')}`];
    const reads = came.body?.getReader();
    for (let part; reads && !(part = await reads.read()).done;) yield [PART, part.value];
    yield [DONE, ''];
  } catch (why) {
    if (!(why instanceof TypeError)) yield [FAILED, 'the line broke before the answer was whole'];
    else if (/GET|HEAD/.test(how.method) && how.body) yield [FAILED, `a browser sends no body with ${how.method}`];
    else yield [FAILED, `the browser got no answer: nothing answers there, or that site does not let pages of other sites ask it${stays ? ', or it leads to another address' : ''}`];
  }
}

async function* messages(socket) {
  const news = [];
  let wake;
  const tell = (one) => {
    news.push(one);
    wake?.();
  };
  let opened = false;
  socket.onopen = () => ((opened = true), tell([HEAD, '']));
  socket.onmessage = ({ data }) => tell(typeof data === 'string' ? [PART, data] : [FAILED, 'what it sent is not UTF-8 text']);
  socket.onclose = ({ wasClean }) => tell(!opened ? [FAILED, 'nothing answers there, or it does not keep a line open'] : wasClean ? [DONE, ''] : [FAILED, 'the line broke']);
  for (;;) {
    while (!news.length) await new Promise((go) => (wake = go));
    yield news.shift();
  }
}

const network = {
  ask(where, size, method, letters, headers, many, body, bytes, stays) {
    turns.mayWait();
    const abort = new AbortController();
    const words = turns.text(headers, many).split('\n').slice(0, -1);
    const pairs = words.flatMap((word, at) => (at % 2 ? [] : [[word, words[at + 1]]]));
    const how = { method: turns.text(method, letters), headers: pairs, body: bytes < 0 ? undefined : turns.bytes(body, bytes).slice(), signal: abort.signal, redirect: stays ? 'error' : 'follow', credentials: 'omit', cache: 'no-store', referrerPolicy: 'no-referrer' };
    return begin(answer(turns.text(where, size), how, stays), { stop: () => abort.abort() });
  },
  connect(where, size) {
    turns.mayWait();
    let socket;
    try {
      socket = new WebSocket(turns.text(where, size));
    } catch {
      return begin([[FAILED, 'the browser opens no such line from this page']][Symbol.iterator]());
    }
    return begin(messages(socket), { socket, stop: () => socket.close(1000) });
  },
  news: turns.waiting(async (of, most) => {
    const it = lines.get(of);
    it.next ??= it.steps.next();
    let late;
    const got = await Promise.race([it.next, new Promise((go) => (late = setTimeout(go, most)))]);
    clearTimeout(late);
    if (!got) return 0;
    it.next = undefined;
    const [what, more] = got.value;
    return () => (turns.hand(more), what);
  }),
  say(of, at, size) {
    const { socket } = lines.get(of);
    if (socket.readyState !== 1) return 0;
    socket.send(turns.text(at, size));
    return 1;
  },
  leave(of) {
    lines.get(of).stop?.();
    lines.delete(of);
  },
};

// ---- The system ----

const view = () => new DataView(turns.exports.memory.buffer);
const settings = [`TZ=${Intl.DateTimeFormat().resolvedOptions().timeZone}`, 'HOME=/'].map((one) => new TextEncoder().encode(`${one}\0`));

/** Gives words as a C program takes them: one after the other, and where each is. */
const sizes = (words) => (count, size) => {
  view().setUint32(count, words.length, true);
  view().setUint32(size, words.reduce((all, word) => all + word.length, 0), true);
  return 0;
};
const give = (words) => (places, to) => {
  for (const word of words) {
    view().setUint32(places, to, true);
    turns.bytes(to, word.length).set(word);
    places += 4;
    to += word.length;
  }
  return 0;
};

/** A folder for this page alone, though pages of one site share what the browser keeps. */
let kept;
const files = new Files(turns, () => (kept ??= storage.getDirectory().then((all) => all.getDirectoryHandle(encodeURIComponent(home), { create: true }))), zone);

const told = [[], []];
files.print = (of, bytes) => {
  const parts = told[of - 1];
  for (let from = 0; from < bytes.length;) {
    const end = bytes.indexOf(10, from);
    parts.push(bytes.subarray(from, end < 0 ? undefined : end));
    if (end < 0) break;
    flush(of);
    from = end + 1;
  }
};
async function flush(of) {
  const parts = told[of - 1].splice(0);
  const words = parts.map((part, at) => new TextDecoder().decode(part, { stream: at + 1 < parts.length })).join('');
  (of === 1 ? console.log : console.error)(words);
}

const system = {
  ...files.imports(),
  clock_res_get: (_, to) => (view().setBigUint64(to, 1000n, true), 0),
  clock_time_get: (which, _, to) => (view().setBigUint64(to, BigInt(Math.round((which ? performance.now() : performance.timeOrigin + performance.now()) * 1e3)) * 1000n, true), 0),
  random_get: (at, size) => {
    for (let from = 0; from < size; from += 65536) crypto.getRandomValues(turns.bytes(at + from, Math.min(65536, size - from)));
    return 0;
  },
  environ_sizes_get: sizes(settings),
  environ_get: give(settings),
  args_sizes_get: sizes([new Uint8Array([108, 0])]),
  args_get: give([new Uint8Array([108, 0])]),
  // Only a program that sleeps asks for this, and a sleep is over when the time is.
  poll_oneoff: turns.waiting(async (asks, to, count, out) => {
    const wait = view().getBigUint64(asks + 24, true);
    const until = view().getUint16(asks + 40, true) & 1;
    await new Promise((go) => setTimeout(go, until ? 0 : Number(wait) / 1e6));
    turns.bytes(to, 32).fill(0);
    view().setBigUint64(to, view().getBigUint64(asks, true), true);
    view().setUint32(out, 1, true);
    return 0;
  }),
  sched_yield: () => 0,
  proc_exit: (code) => {
    throw new Ended(code);
  },
};

const compiled = async () => {
  const file = new URL('program.wasm', import.meta.url);
  // Not every web host says what kind of file this is.
  return WebAssembly.compileStreaming(fetch(file)).catch(async () => WebAssembly.compile(await (await fetch(file)).arrayBuffer()));
};

function ended(why) {
  [1, 2].filter((of) => told[of - 1].length).forEach(flush);
  if (why && !(why instanceof Ended)) {
    console.error(why);
    const words = why instanceof RangeError ? 'This program calls itself deeper than the browser has room for.' : `This program stopped in a way that Lidra did not expect.\n${why.message}`;
    postMessage({ show: JSON.stringify([{ End: { words } }]) });
  }
  postMessage({ ended: true });
}

compiled().then(async (program) => {
  const wanted = WebAssembly.Module.imports(program);
  const names = new Set(wanted.filter(({ module }) => module !== 'lidra').map(({ name }) => name));
  const rest = Object.fromEntries([...names].filter((name) => !system[name]).map((name) => [name, () => 52]));
  const calls = wanted.some(({ module, name }) => module === 'lidra' && name === 'call');
  const libraries = calls && (await (await import('./libraries.js')).libraries(turns));
  const imports = { lidra: turns.imports({ ...page, ...network, ...libraries }), wasi_snapshot_preview1: { ...rest, ...system } };
  turns.start(await WebAssembly.instantiate(program, imports), ended);
}).catch(ended);
