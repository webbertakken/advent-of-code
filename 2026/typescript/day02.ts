import { readFileSync } from 'node:fs'

const waypointColours = 'roygbv'
const startColour = 'r'

const indexOf = (colour: string): number => {
  const index = waypointColours.indexOf(colour)
  if (index === -1) throw new Error(`Unknown waypoint colour: ${colour}`)
  return index
}

// The robot always moves forward, so reaching its own colour takes a full cycle.
export const distanceBetween = (from: string, to: string): number => {
  const cycle = waypointColours.length
  return ((indexOf(to) - indexOf(from) - 1 + cycle) % cycle) + 1
}

// Part 1
export const distanceTravelled = (program: string): number => {
  let position = startColour
  let distance = 0
  for (const colour of program.trim()) {
    distance += distanceBetween(position, colour)
    position = colour
  }
  return distance
}

if (import.meta.filename === process.argv[1]) {
  const input = readFileSync(new URL('../input/day02.txt', import.meta.url), 'utf8')
  console.log('Distance travelled:', distanceTravelled(input))
}
