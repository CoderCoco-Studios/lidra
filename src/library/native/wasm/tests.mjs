// Runs the tests of a program, built for WebAssembly, in Node: docs/intent/wasm/wasm-design.md
import { existsSync, writeSync, readFileSync } from 'node:fs';
import process from 'node:process';
import { WASI } from 'node:wasi';
import { Worker } from 'node:worker_threads';
import { Ended, Turns, suspends } from './turns.js';

const [, , file, seconds, ...words] = process.argv;
const wasi = new WASI({ version: 'preview1', args: [file, ...words], env: process.env, preopens: { '/': '/' } });
const system = { ...wasi.wasiImport };
const turns = new Turns();

// Whoever never waits lets nothing else here run, so another thread looks at the time.
const said = new Int32Array(new SharedArrayBuffer(4));
const watch = `const { workerData: [said, seconds] } = require('node:worker_threads');
let before = -1;
setInterval(() => {
  if (said[0] === before) {
    require('node:fs').writeSync(2, 'it was still running after ' + seconds + ' seconds');
    process.kill(process.pid, 'SIGKILL');
  }
  before = said[0];
}, seconds * 1000);`;
new Worker(watch, { eval: true, workerData: [said, Number(seconds)] }).unref();

system.fd_write = (...given) => {
  said[0]++;
  return wasi.wasiImport.fd_write(...given);
};
system.proc_exit = (code) => {
  throw new Ended(code);
};

let over = false;
function ended(why) {
  over = true;
  if (why instanceof Ended) process.exit(why.code);
  if (!why) process.exit(0);
  writeSync(2, String(why.stack ?? why));
  process.exit(1);
}
process.on('exit', () => {
  if (over) return;
  writeSync(2, 'it waits for what never comes');
  process.exitCode = 1;
});

// @spec WEBJS-005
let libraries = {};
if (existsSync(new URL('packages.js', import.meta.url))) {
  const { asPage } = await import('./as_page.mjs');
  const { access } = await import('./packages.js');
  asPage(access.some((kind) => kind === 'Network' || kind === 'everything'));
  // What a library prints is not what a test says.
  console.log = console.info = console.debug = console.error;
  libraries = await (await import('./libraries.js')).libraries(turns);
  // The words are those that `prove.rs` looks for.
  if (!suspends) libraries.later = () => ended(new Error('it waits for a library, which this Node cannot'));
}

const { instance } = await WebAssembly.instantiate(readFileSync(file), { wasi_snapshot_preview1: system, lidra: turns.imports(libraries) });
if (suspends) {
  wasi.finalizeBindings(instance);
  turns.start(instance, ended);
} else {
  turns.exports = instance.exports;
  try {
    wasi.start(instance);
    ended();
  } catch (why) {
    ended(why);
  }
}
