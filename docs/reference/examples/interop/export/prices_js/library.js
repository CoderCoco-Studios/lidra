import * as lidra from "./lidra.js";

export { LidraBug } from "./lidra.js";

const Line$ = lidra.record("a Line", () => [["name", lidra.text], ["price", lidra.said("a Decimal such as 2.50")], ["count", lidra.int]]);
const Order$ = lidra.record("an Order", () => [["lines", lidra.list(Line$)], ["code", lidra.option(lidra.text)]]);
export const NoSuchCode = lidra.error("NoSuchCode", (it) => `No offer has the code ${it.code}.`, [["code", lidra.text]]);

const library = lidra.library([NoSuchCode]);
export const begin = library.begin;

export const total = library.one(0, "order", Order$, lidra.said("a Decimal such as 2.50"));
export const inCents = library.many(1, "inCents", [
  ["amount", lidra.int],
  ["rate", lidra.int, true],
], lidra.int);
export const keepThose = library.many(2, "keepThose", [
  ["lines", lidra.list(Line$)],
  ["pick", lidra.given([Line$], lidra.bool, [])],
], lidra.list(Line$));
