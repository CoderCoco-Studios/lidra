import { readFileSync } from "node:fs";
import { host } from "./wasm.js";
import { begin } from "./library.js";

begin(host(new WebAssembly.Module(readFileSync(new URL("./library.wasm", import.meta.url)))));

export {
  LidraBug,
  NoSuchCode,
  total,
  inCents,
  keepThose,
} from "./library.js";
