import fs from "node:fs"; import { WASI } from "node:wasi";
const wasi = new WASI({ version: "preview1" });
let it, depth = 0;
const words = (at, size) => Buffer.from(it.memory.buffer, at, size).toString();
const put = (at, text) => { const b = Buffer.from(text); b.copy(Buffer.from(it.memory.buffer, at, 4096)); return BigInt(b.length); };
const fns = {
  1: t => t.toUpperCase(),
  2: t => { if (t == "two") throw Error("no two"); return t; },
  3: t => { const [a, b] = t.split("/"); return a < b ? "" : a > b ? "xx" : "x"; },
  4: t => { it.replace(1); return t; },
  5: t => { if (t == "b/c.txt") throw Error("walk"); return t; },
  6: t => t,
};
const imports = { ...wasi.getImportObject(), lidra: { call: (which, at, size) => { try { return put(at, fns[which](words(at, size))); } catch (e) { console.log("   in the program:", e.message.slice(0,80)); return -1n; } } } };
const made = await WebAssembly.instantiate(fs.readFileSync("t.wasm"), imports);
it = made.instance.exports; wasi.initialize(made.instance);
const at = it.roomfor();
const show = (name, n) => console.log(name, n, n > 0 ? words(at, n) : "");
show("replace", it.replace(1)); show("replace that fails", it.replace(2)); show("replace after it", it.replace(1));
show("sort", it.sort(3)); show("walk", it.walk(5));
show("goroutines", it.many(6)); 
it.keep(1); show("kept", it.usekept());
let t = performance.now(); it.tight(6, 200000); console.log("ns a call", (performance.now() - t) * 5);
try { show("calls itself", it.replace(4)); } catch (e) { console.log("calls itself:", e.message); }
try { show("after", it.replace(1)); } catch (e) { console.log("after:", e.message); }
