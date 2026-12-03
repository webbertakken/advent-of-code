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

const countColours = (program: string): number[] => {
  const counts = Array.from(waypointColours, () => 0)
  for (const colour of program.trim()) counts[indexOf(colour)]! += 1
  return counts
}

// Distances 6 down to 1: the robot's own colour first, then each one behind it.
const coloursFurthestFirst = (position: number): number[] => {
  const cycle = waypointColours.length
  return Array.from(waypointColours, (_, step) => (position - step + cycle) % cycle)
}

// Part 2
export const furthestDistanceTravelled = (program: string): number => {
  const remaining = countColours(program)
  let position = indexOf(startColour)
  let distance = 0
  for (let left = program.trim().length; left > 0; left -= 1) {
    const next = coloursFurthestFirst(position).find((colour) => remaining[colour]! > 0)!
    remaining[next]! -= 1
    distance += distanceBetween(waypointColours[position]!, waypointColours[next]!)
    position = next
  }
  return distance
}

if (import.meta.filename === process.argv[1]) {
  const input = readFileSync(new URL('../input/day02.txt', import.meta.url), 'utf8')
  console.log('Distance travelled:', distanceTravelled(input))
  console.log('Furthest distance travelled:', furthestDistanceTravelled(input))
}
