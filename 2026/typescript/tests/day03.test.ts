import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import { countSquares } from '../day03'

const example = readFileSync(new URL('../../input/day03-example.txt', import.meta.url), 'utf8')
const input = readFileSync(new URL('../../input/day03.txt', import.meta.url), 'utf8')

const map = (...rows: string[]): string => rows.join('\n')

describe('Day 03', () => {
  describe('countSquares', () => {
    it.each([
      map('#...#', '.....', '.....', '.....', '#...#'),
      map('.#..#', '.....', '.....', '.#..#', '.....'),
      map('.....', '.....', '.##..', '.##..', '.....'),
      map('#.###', '.##.#', '##.##', '.#.#.', '.##.#'),
    ])('finds one square in %s', (trees) => {
      expect(countSquares(trees)).toEqual(1)
    })

    it.each([
      map('#..#', '.##.', '.##.', '#..#'),
      map('#...#', '.....', '..#.#', '.....', '#.#.#'),
      map('#...#..', '.......', '..#...#', '.......', '#...#..', '.......', '..#...#'),
      map('.##..', '.##.#', '.....', '#.##.', '..##.'),
    ])('finds two squares in %s', (trees) => {
      expect(countSquares(trees)).toEqual(2)
    })

    it('finds four small squares and one large', () => {
      expect(countSquares(example)).toEqual(5)
    })

    it('finds 30 squares in a full forest', () => {
      expect(countSquares(map('#####', '#####', '#####', '#####', '#####'))).toEqual(30)
    })

    it('ignores a trailing newline', () => {
      expect(countSquares('##\n##\n')).toEqual(1)
    })

    it('finds nothing in an empty map', () => {
      expect(countSquares('\n')).toEqual(0)
    })

    it('works with real input', () => {
      expect(countSquares(input)).toEqual(405)
    })
  })
})
