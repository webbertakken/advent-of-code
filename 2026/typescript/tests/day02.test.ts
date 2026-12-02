import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import { distanceBetween, distanceTravelled, furthestDistanceTravelled } from '../day02'

const input = readFileSync(new URL('../../input/day02.txt', import.meta.url), 'utf8')

describe('Day 02', () => {
  describe('distanceBetween', () => {
    it('moves 1 to the waypoint directly ahead', () => {
      expect(distanceBetween('r', 'o')).toEqual(1)
    })

    it('moves a full cycle of 6 to the same colour', () => {
      expect(distanceBetween('r', 'r')).toEqual(6)
    })

    it('wraps around past violet', () => {
      expect(distanceBetween('b', 'o')).toEqual(3)
    })
  })

  describe('distanceTravelled', () => {
    it.each([
      ['obbvb', 16],
      ['roygbv', 11],
      ['vbgyor', 30],
      ['vvvvvv', 35],
    ])('travels the example program %s a distance of %i', (program, distance) => {
      expect(distanceTravelled(program)).toEqual(distance)
    })

    it('ignores a trailing newline', () => {
      expect(distanceTravelled('obbvb\n')).toEqual(16)
    })

    it('rejects an unknown colour', () => {
      expect(() => distanceTravelled('ox')).toThrow('Unknown waypoint colour: x')
    })

    it('works with real input', () => {
      expect(distanceTravelled(input)).toEqual(3697)
    })
  })

  describe('furthestDistanceTravelled', () => {
    it.each([
      ['rybryb', 32],
      ['vrvbvg', 33],
      ['groovyyoyo', 55],
      ['roygbvroygbvroygbv', 103],
    ])('rearranges the example program %s to travel %i', (program, distance) => {
      expect(furthestDistanceTravelled(program)).toEqual(distance)
    })

    it('travels nothing with an empty program', () => {
      expect(furthestDistanceTravelled('\n')).toEqual(0)
    })

    it('rejects an unknown colour', () => {
      expect(() => furthestDistanceTravelled('ox')).toThrow('Unknown waypoint colour: x')
    })

    it('works with real input', () => {
      expect(furthestDistanceTravelled(input)).toEqual(6109)
    })
  })
})
