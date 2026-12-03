import { readFileSync } from 'node:fs'
import { test } from 'vitest'
import { distanceTravelled, furthestDistanceTravelled } from '../day02'

const input = readFileSync(new URL('../../input/day02.txt', import.meta.url), 'utf8')

test('day02', async ({ bench }) => {
  await bench('part 1', () => distanceTravelled(input)).run()
  await bench('part 2', () => furthestDistanceTravelled(input)).run()
})
