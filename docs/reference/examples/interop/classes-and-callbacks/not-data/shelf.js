export class Shelf {
  static made = 0
  static empty() { return new Shelf('empty') }
  constructor(label) { this.label = label; this.items = []; Shelf.made++ }
  put(item) { this.items.push(item); return this.items.length }
  all() { return this.items }
  takeFrom(other) { this.items.push(...other.items); return this.items.length }
  close() { console.error(`closed ${this.label}`) }
}

export function find(shelves, label) { return shelves.find((shelf) => shelf.label === label) ?? null }
