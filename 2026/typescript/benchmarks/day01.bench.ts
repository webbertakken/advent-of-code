import { readFileSync } from 'node:fs'
import { test } from 'vitest'
import { productOfThreeLeastCommonIds, productOfThreeMostCommonIds } from '../day01'

const input = readFileSync(new URL('../../input/day01.txt', import.meta.url), 'utf8')

test('day01', async ({ bench }) => {
  await bench('part 1', () => productOfThreeMostCommonIds(input)).run()
  await bench('part 2', () => productOfThreeLeastCommonIds(input)).run()
})
