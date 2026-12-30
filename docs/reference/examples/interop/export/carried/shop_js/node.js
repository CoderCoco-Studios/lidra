import { createRequire } from "node:module";
import { host } from "./native.js";
import { begin } from "./library.js";

begin(host(createRequire(import.meta.url), "lidra_92545b4a91f1468c78d52176_"));

export {
  LidraBug,
  JSError,
  slug,
  shout,
} from "./library.js";
