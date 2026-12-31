import { host } from "./wasm.js";
import { begin } from "./library.js";

const built = await fetch(new URL("./library.wasm", import.meta.url));
if (!built.ok) throw new Error(`library.wasm could not be loaded: ${built.status}`);
begin(host(await WebAssembly.compile(await built.arrayBuffer())));

export {
  LidraBug,
  NoSuchCode,
  total,
  inCents,
  keepThose,
} from "./library.js";
