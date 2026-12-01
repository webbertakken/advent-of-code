import { readFileSync } from 'node:fs'

export const parseIds = (input: string): number[] => input.trim().split('\n').map(Number)

const countOccurrences = (ids: Iterable<number>): Map<number, number> => {
  const counts = new Map<number, number>()
  for (const id of ids) counts.set(id, (counts.get(id) ?? 0) + 1)
  return counts
}

export const mostCommonIds = (ids: Iterable<number>, amount: number): number[] =>
  [...countOccurrences(ids)]
    .sort(([, countA], [, countB]) => countB - countA)
    .slice(0, amount)
    .map(([id]) => id)

// Part 1
export const productOfThreeMostCommonIds = (input: string): number =>
  mostCommonIds(parseIds(input), 3).reduce((product, id) => product * id, 1)

if (import.meta.filename === process.argv[1]) {
  const input = readFileSync(new URL('../input/day01.txt', import.meta.url), 'utf8')
  console.log('Product of the three most common IDs:', productOfThreeMostCommonIds(input))
}
