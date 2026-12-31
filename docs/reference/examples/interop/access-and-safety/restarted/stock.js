export class Basket {
  constructor() { this.items = [] }
  add(item) { this.items.push(item); return this.items.length }
}

export function shutDown() { process.exit(3) }
