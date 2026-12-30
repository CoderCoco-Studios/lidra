/**
 * Shop 1.2.0. Name the pages of a shop.
 * It uses slugify for JavaScript, which may reach nothing outside it. The machine that runs it needs Node.
 */

/** A fault in the library, with the words of it. The program that called it can go on. */
export class LidraBug extends Error {}

/** A library that this one uses failed, and said why. */
export class JSError extends Error {
  library: string;
  name_: string;
  code: string;
  said: string;
  trace: string;
  constructor(values: {
    library: string;
    name_: string;
    code: string;
    said: string;
    trace: string;
  });
}

/**
 * Name the pages of a shop.
 * @throws {JSError} A library that this one uses failed, and said why.
 */
export function slug(title: string): Promise<string>;

/** Name the pages of a shop. */
export function shout(title: string): string;
