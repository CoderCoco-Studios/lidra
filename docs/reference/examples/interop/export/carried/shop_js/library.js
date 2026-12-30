import * as lidra from "./lidra.js";

export { LidraBug } from "./lidra.js";

export const JSError = lidra.error("JSError", (it) => `${it.said}`, [["library", lidra.text], ["name_", lidra.text], ["code", lidra.text], ["said", lidra.text], ["trace", lidra.text]]);

const library = lidra.library([JSError]);
export const begin = library.begin;

export const slug = library.later.one(0, "title", lidra.text, lidra.text);
export const shout = library.one(1, "title", lidra.text, lidra.text);
