import * as lidra from "./lidra.js";

export { LidraBug } from "./lidra.js";

const Email$ = lidra.named(() => lidra.text);
const Color$ = lidra.names("a Color", ["Red", "Green", "Blue"]);
const Point$ = lidra.record("a Point", () => [["x", lidra.float], ["y", lidra.float]]);
const Shape$ = lidra.cases("a Shape", () => [
  ["Nowhere", []],
  ["Circle", [["at", Point$], ["size", lidra.float]]],
  ["Path", [["points", lidra.list(Point$)], ["kind_", Color$]]],
]);
const Span$ = lidra.record("a Span", () => [["first", lidra.int], ["last", lidra.int]]);
const Weekday$ = lidra.names("a Weekday", ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"]);
const Json_$ = lidra.json;
const Sample$ = lidra.record("a Sample", () => [["yes", lidra.bool], ["whole", lidra.int], ["small", lidra.whole("an Int32", -2147483648, 2147483647)], ["byte", lidra.whole("a UInt8", 0, 255)], ["large", lidra.uint64], ["near", lidra.float], ["single", lidra.float32], ["exact", lidra.said("a Decimal such as 2.50")], ["words", lidra.text], ["raw", lidra.bytes], ["email", Email$], ["color", Color$], ["shape", Shape$], ["span", lidra.option(Span$)], ["names", lidra.list(lidra.text)], ["ages", lidra.map(lidra.text, lidra.int)], ["colors", lidra.set(Color$)], ["day", lidra.said("a date such as 2027-01-05")], ["at", lidra.said("a time such as 2027-01-05T09:30:00Z")], ["noon", lidra.said("a time such as 09:30:00")], ["long", lidra.said("a Duration in seconds, such as 90 or 0.5")], ["weekday", Weekday$], ["data", Json_$]]);
export const TooFar = lidra.error("TooFar", (it) => `The point is ${it.by} too far out.`, [["point", Point$], ["by", lidra.float]]);
export const EmailHasAt = lidra.error("EmailHasAt", (it) => `An address has an @ in it.`, []);
export const SpanInOrder = lidra.error("SpanInOrder", (it) => `A span ends after it starts.`, []);

const library = lidra.library([TooFar, EmailHasAt, SpanInOrder]);
export const begin = library.begin;

export const Email = library.one(3, "value", Email$, Email$);
export const Span = library.one(7, "value", Span$, Span$);
export const same = library.one(0, "sample", Sample$, Sample$);
export const mail = library.one(1, "address", Email$, lidra.text);
export const farthest = library.many(2, "farthest", [
  ["points", lidra.list(Point$)],
  ["from", Point$, true],
], lidra.option(Point$));
export const origin = { x: 0.0, y: 0.0 };
export const most = 100;
