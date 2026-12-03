import { readFileSync } from 'node:fs'
import { test } from 'vitest'
import { countRotatedSquares, countSquares } from '../day03'

const input = readFileSync(new URL('../../input/day03.txt', import.meta.url), 'utf8')

test('day03', async ({ bench }) => {
  await bench('part 1', () => countSquares(input)).run()
  await bench('part 2', () => countRotatedSquares(input)).run()
})
