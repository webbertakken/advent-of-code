import { readFileSync } from 'node:fs'

const tree = '#'

// A square is two trees on one row whose gap is repeated, straight down, by two more trees.
export const countSquares = (map: string): number => {
  const rows = map.trim().split('\n')
  let squares = 0
  for (const [y, row] of rows.entries()) {
    const trees = [...row].flatMap((cell, x) => (cell === tree ? [x] : []))
    for (const [i, left] of trees.entries()) {
      for (const right of trees.slice(i + 1)) {
        const bottom = rows[y + right - left]
        if (bottom?.[left] === tree && bottom[right] === tree) squares += 1
      }
    }
  }
  return squares
}

type Point = { readonly x: number; readonly y: number }

const treesIn = (rows: readonly string[]): Point[] =>
  rows.flatMap((row, y) => [...row].flatMap((cell, x) => (cell === tree ? [{ x, y }] : [])))

// Part 2
// Walking a square's edges in one turning direction, exactly one edge points right and not up:
// counting only that edge counts each square once, at any rotation.
export const countRotatedSquares = (map: string): number => {
  const rows = map.trim().split('\n')
  const isTree = (x: number, y: number): boolean => rows[y]?.[x] === tree
  // In reading order, a tree that lies right of and not above another always comes after it.
  const trees = treesIn(rows)
  let squares = 0
  for (const [i, from] of trees.entries()) {
    for (const to of trees.slice(i + 1)) {
      const dx = to.x - from.x
      const dy = to.y - from.y
      if (dx <= 0) continue
      if (isTree(from.x - dy, from.y + dx) && isTree(to.x - dy, to.y + dx)) {
        squares += 1
      }
    }
  }
  return squares
}

if (import.meta.filename === process.argv[1]) {
  const input = readFileSync(new URL('../input/day03.txt', import.meta.url), 'utf8')
  console.log('Squares:', countSquares(input))
  console.log('Rotated squares:', countRotatedSquares(input))
}
