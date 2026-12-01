import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import {
  idsByOccurrence,
  parseIds,
  productOfThreeLeastCommonIds,
  productOfThreeMostCommonIds,
} from '../day01'

const example = readFileSync(new URL('../../input/day01-example.txt', import.meta.url), 'utf8')
const input = readFileSync(new URL('../../input/day01.txt', import.meta.url), 'utf8')

describe('Day 01', () => {
  describe('parseIds', () => {
    it('reads one id per line, ignoring a trailing newline', () => {
      expect(parseIds('57\n55\n57\n')).toEqual([57, 55, 57])
    })
  })

  describe('idsByOccurrence', () => {
    it('orders distinct ids from most to least common', () => {
      expect(idsByOccurrence([1, 3, 2, 3, 2, 3])).toEqual([3, 2, 1])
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

  describe('productOfThreeLeastCommonIds', () => {
    it('works with example input', () => {
      expect(productOfThreeLeastCommonIds(example)).toEqual(193050)
    })

    it('works with real input', () => {
      expect(productOfThreeLeastCommonIds(input)).toEqual(136246968)
    })
  })
})
