import * as lidra from "./lidra.js";

export { LidraBug } from "./lidra.js";

export const Files = lidra.access("Files", ["inside", "ofApp"]);
const Files$ = lidra.handed(Files);
export const FileError = lidra.error("FileError", (it) => `${it.name_} could not be used: ${it.why}.`, [["name_", lidra.text], ["why", lidra.text]]);
export const Missing = lidra.error("Missing", (it) => `There is no order ${it.name_}.`, [["name_", lidra.text]]);

const library = lidra.library([FileError, Missing]);
export const begin = library.begin;

export const save = library.later.many(0, "save", [
  ["name", lidra.text],
  ["lines", lidra.list(lidra.text)],
  ["files", Files$],
], undefined);
export const load = library.later.many(1, "load", [
  ["name", lidra.text],
  ["files", Files$],
], lidra.list(lidra.text));
export const count = library.one(2, "lines", lidra.list(lidra.text), lidra.int);
