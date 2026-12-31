/** Prices 0.1.0. Work out what an order costs. */

/** A fault in the library, with the words of it. The program that called it can go on. */
export class LidraBug extends Error {}

export interface Line {
  name: string;
  /** a Decimal such as "2.50" */
  price: string;
  count: number;
}

export interface Order {
  lines: Line[];
  code?: string | null;
}

/** No offer has the code {code}. */
export class NoSuchCode extends Error {
  code: string;
  constructor(values: {
    code: string;
  });
}

/**
 * Work out what an order costs.
 * rule never_negative: A total is never below zero.
 * @returns a Decimal such as "2.50"
 * @throws {NoSuchCode} No offer has the code {code}.
 */
export function total(order: Order): string;

/** Work out what an order costs. */
export function inCents(inputs: {
  amount: number;
  rate?: number;
}): number;

/** Work out what an order costs. */
export function keepThose(inputs: {
  lines: Line[];
  pick: (line: Line) => boolean;
}): Line[];
