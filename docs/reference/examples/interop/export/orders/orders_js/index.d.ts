/** Orders 1.2.0. Keep the orders of a shop. */

/** A fault in the library, with the words of it. The program that called it can go on. */
export class LidraBug extends Error {}

/** Files for a call to use, all or a part. */
export class Files {
  #private;
  private constructor();
  static readonly all: Files;
  static inside(folder: string): Files;
  static ofApp(name: string): Files;
  inside(folder: string): Files;
  ofApp(name: string): Files;
}

/** {name} could not be used: {why}. */
export class FileError extends Error {
  name_: string;
  why: string;
  constructor(values: {
    name_: string;
    why: string;
  });
}

/** There is no order {name}. */
export class Missing extends Error {
  name_: string;
  constructor(values: {
    name_: string;
  });
}

/**
 * Keep the orders of a shop.
 * @throws {FileError} {name} could not be used: {why}.
 */
export function save(inputs: {
  name: string;
  lines: string[];
  files: Files;
}): Promise<void>;

/**
 * Keep the orders of a shop.
 * @throws {FileError} {name} could not be used: {why}.
 * @throws {Missing} There is no order {name}.
 */
export function load(inputs: {
  name: string;
  files: Files;
}): Promise<string[]>;

/** Keep the orders of a shop. */
export function count(lines: string[]): number;
