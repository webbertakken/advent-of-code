import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import { mostCommonIds, parseIds, productOfThreeMostCommonIds } from '../day01'

const example = readFileSync(new URL('../../input/day01-example.txt', import.meta.url), 'utf8')
const input = readFileSync(new URL('../../input/day01.txt', import.meta.url), 'utf8')

describe('Day 01', () => {
  describe('parseIds', () => {
    it('reads one id per line, ignoring a trailing newline', () => {
      expect(parseIds('57\n55\n57\n')).toEqual([57, 55, 57])
    })
  })

  describe('mostCommonIds', () => {
    it('orders ids from most to least common', () => {
      expect(mostCommonIds([1, 2, 2, 3, 3, 3], 3)).toEqual([3, 2, 1])
    })

    it('returns only the requested amount', () => {
      expect(mostCommonIds([1, 2, 2, 3, 3, 3], 1)).toEqual([3])
    })
  })

  describe('productOfThreeMostCommonIds', () => {
    it('works with example input', () => {
      expect(productOfThreeMostCommonIds(example)).toEqual(186276)
    })

    it('works with real input', () => {
      expect(productOfThreeMostCommonIds(input)).toEqual(239018234)
    })
  })
})
