import { readFileSync } from 'node:fs'

export const parseIds = (input: string): number[] => input.trim().split('\n').map(Number)

const countOccurrences = (ids: Iterable<number>): Map<number, number> => {
  const counts = new Map<number, number>()
  for (const id of ids) counts.set(id, (counts.get(id) ?? 0) + 1)
  return counts
}

export const idsByOccurrence = (ids: Iterable<number>): number[] =>
  [...countOccurrences(ids)].sort(([, countA], [, countB]) => countB - countA).map(([id]) => id)

const product = (numbers: number[]): number => numbers.reduce((total, n) => total * n, 1)

// Part 1
export const productOfThreeMostCommonIds = (input: string): number =>
  product(idsByOccurrence(parseIds(input)).slice(0, 3))

// Part 2
export const productOfThreeLeastCommonIds = (input: string): number =>
  product(idsByOccurrence(parseIds(input)).slice(-3))

if (import.meta.filename === process.argv[1]) {
  const input = readFileSync(new URL('../input/day01.txt', import.meta.url), 'utf8')
  console.log('Product of the three most common IDs:', productOfThreeMostCommonIds(input))
  console.log('Product of the three least common IDs:', productOfThreeLeastCommonIds(input))
}
