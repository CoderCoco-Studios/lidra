export class Shelf {
  static made: number
  static empty(): Shelf
  constructor(label: string)
  label: string
  put(item: string): number
  all(): string[]
  takeFrom(other: Shelf): number
  close(): void
}
export function find(shelves: Shelf[], label: string): Shelf | null
