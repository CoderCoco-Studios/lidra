import { WASI } from "node:wasi"; import fs from "node:fs";
const w = new WASI({ version: "preview1", args: process.argv.slice(2), preopens: { ".": "." } });
const m = await WebAssembly.compile(fs.readFileSync(process.argv[2]));
const i = await WebAssembly.instantiate(m, w.getImportObject());
process.exit(w.start(i));
