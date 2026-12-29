// Runs the program inside the page.
const waits = new Map(); let mem, run, exp, line; const said = [];
const lidra = {
  wait: new WebAssembly.Suspending((at, ms) => new Promise((go) => { const me = { go }; const all = waits.get(at) ?? []; waits.set(at, all); all.push(me); if (ms >= 0) setTimeout(() => { const i = all.indexOf(me); if (i >= 0) { all.splice(i, 1); go(1); } }, ms); })),
  wake: (at, every) => { const all = waits.get(at); if (all) for (const one of all.splice(0, every ? all.length : 1)) one.go(0); },
  spawn: (it) => { queueMicrotask(() => run(it)); },
  show: (at, size) => { const data = new TextDecoder().decode(new Uint8Array(mem.buffer, at, size)); queueMicrotask(() => postMessage(data)); },
  next: () => 0,
};
const view = () => new DataView(mem.buffer);
const wasi = new Proxy({
  clock_time_get: (id, p, out) => { view().setBigUint64(out, BigInt(Math.round((id ? performance.now() : Date.now()) * 1e6)), true); return 0; },
  random_get: (at, n) => { crypto.getRandomValues(new Uint8Array(mem.buffer, at, n)); return 0; },
  environ_sizes_get: (a, b) => { view().setUint32(a, 0, true); view().setUint32(b, 0, true); return 0; }, environ_get: () => 0,
  args_sizes_get: (a, b) => { view().setUint32(a, 0, true); view().setUint32(b, 0, true); return 0; }, args_get: () => 0,
  fd_write: (fd, v, n, out) => { let text = '', size = 0; for (let i = 0; i < n; i++) { const at = view().getUint32(v + 8 * i, true), len = view().getUint32(v + 8 * i + 4, true); text += new TextDecoder().decode(new Uint8Array(mem.buffer, at, len)); size += len; } console.log(text); view().setUint32(out, size, true); return 0; },
  proc_exit: (code) => { throw Error('exit ' + code); },
}, { get: (all, name) => all[name] ?? ((...a) => { console.log('wasi', name, ...a); return 8; }) });
async function start() {
  const t = performance.now();
  const mod = await WebAssembly.compileStreaming(fetch(new URL(location.href).searchParams.get('w')));
  const imports = {}; for (const { module, name } of WebAssembly.Module.imports(mod)) (imports[module] ??= {})[name] = module === 'lidra' ? lidra[name] : wasi[name];
  exp = (await WebAssembly.instantiate(mod, imports)).exports; mem = exp.memory;
  run = WebAssembly.promising(exp.lidra_run);
  const main = WebAssembly.promising(exp._start)(); main.catch((e) => console.log('end', String(e.stack)));
  setTimeout(() => { postMessage('');console.log('started in', performance.now() - t); }, 50);
}
start();
onmessage = ({ data }) => { const bytes = new TextEncoder().encode(data); const at = exp.lidra_report(bytes.length); new Uint8Array(mem.buffer, at, bytes.length).set(bytes); };
