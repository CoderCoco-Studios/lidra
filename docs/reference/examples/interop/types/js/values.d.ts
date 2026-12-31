export function describe(it: unknown): string
export function whole(n: number): number
export function big(): number
export function fraction(): number
export function half(n: number): number
export function money(price: string): string
export function reversed(bytes: Uint8Array): Uint8Array
export function nextDay(date: Date): Date
export function sizes(words: string[]): Record<string, number>
export interface Person { firstName: string; lastName?: string }
export function swap(person: Person): Person
export function find(words: string[], start: string): string | undefined
export function kinds(): string[]
export function show(it: unknown): string
