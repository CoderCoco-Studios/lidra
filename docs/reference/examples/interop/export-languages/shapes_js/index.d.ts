/** Shapes 0.1.0. Show how each kind of value looks in another language. */

/** A fault in the library, with the words of it. The program that called it can go on. */
export class LidraBug extends Error {}

/**
 * An address, so that no other text is taken for one.
 * rule has_at: An address has an @ in it.
 */
export type Email = string & { readonly [brand]: "Email" };

export type Color = "Red" | "Green" | "Blue";

export interface Point {
  x: number;
  y: number;
}

export type Shape =
  | { kind: "Nowhere" }
  | {
      kind: "Circle";
      at: Point;
      size: number;
    }
  | {
      kind: "Path";
      points: Point[];
      kind_: Color;
    };

/** rule in_order: A span ends after it starts. */
export interface Span {
  first: number;
  last: number;
}

export type Weekday = "Monday" | "Tuesday" | "Wednesday" | "Thursday" | "Friday" | "Saturday" | "Sunday";


export interface Sample {
  yes: boolean;
  whole: number;
  /** a whole number from -2147483648 to 2147483647 */
  small: number;
  /** a whole number from 0 to 255 */
  byte: number;
  /** a whole number from 0 to 18446744073709551615 */
  large: bigint;
  near: number;
  /** a number that a Float32 holds exactly */
  single: number;
  /** a Decimal such as "2.50" */
  exact: string;
  words: string;
  raw: Uint8Array;
  email: Email;
  color: Color;
  shape: Shape;
  span?: Span | null;
  names: string[];
  ages: Map<string, number>;
  colors: Set<Color>;
  /** a date such as 2027-01-05 */
  day: string;
  /** a time such as 2027-01-05T09:30:00Z */
  at: string;
  /** a time such as 09:30:00 */
  noon: string;
  /** a Duration in seconds, such as "90" or "0.5" */
  long: string;
  weekday: Weekday;
  data: Json;
}

/** The point is {by} too far out. */
export class TooFar extends Error {
  point: Point;
  by: number;
  constructor(values: {
    point: Point;
    by: number;
  });
}

/** An address has an @ in it. */
export class EmailHasAt extends Error {
  constructor();
}

/** A span ends after it starts. */
export class SpanInOrder extends Error {
  constructor();
}

/**
 * Makes an Email, whose rules it has to keep.
 * @throws {EmailHasAt} An address has an @ in it.
 */
export function Email(value: string): Email;

/**
 * Makes a Span, whose rules it has to keep.
 * @throws {SpanInOrder} A span ends after it starts.
 */
export function Span(value: Span): Span;

/**
 * Show how each kind of value looks in another language.
 * @throws {EmailHasAt} An address has an @ in it.
 * @throws {SpanInOrder} A span ends after it starts.
 */
export function same(sample: Sample): Sample;

/**
 * Show how each kind of value looks in another language.
 * @throws {EmailHasAt} An address has an @ in it.
 */
export function mail(address: Email): string;

/**
 * Show how each kind of value looks in another language.
 * @throws {TooFar} The point is {by} too far out.
 */
export function farthest(inputs: {
  points: Point[];
  from?: Point;
}): Point | null;

export const origin: Point;

export const most: number;

declare const brand: unique symbol;

/** What JSON can hold. */
export type Json = null | boolean | number | string | Json[] | { [name: string]: Json };
