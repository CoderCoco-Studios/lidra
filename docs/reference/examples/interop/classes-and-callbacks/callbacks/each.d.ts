export function each(words: string[], change: (word: string) => string): string[]
export function careful(words: string[], change: (word: string) => string): string[]
export function keep(change: (word: string) => string): void
export function useKept(word: string): string
export function later(change: (word: string) => string, ms: number): void
export function whatWasSaid(): string
