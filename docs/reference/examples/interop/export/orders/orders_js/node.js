import { createRequire } from "node:module";
import { host } from "./native.js";
import { begin } from "./library.js";

begin(host(createRequire(import.meta.url), "lidra_4f76d8476e48cfcabda6d15e_"));

export {
  LidraBug,
  Files,
  FileError,
  Missing,
  save,
  load,
  count,
} from "./library.js";
