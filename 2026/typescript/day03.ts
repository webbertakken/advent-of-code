import { readFileSync } from 'node:fs'

type Point = { readonly x: number; readonly y: number }

const Point = {
  // The step from one point to another, turned a quarter clockwise on screen: right becomes down.
  // One allocation instead of a subtraction and a turn: it runs for every pair of trees.
  turnedStep: (from: Point, to: Point): Point => ({ x: from.y - to.y, y: to.x - from.x }),
} as const

const tree = '#'
const ground = '.'

type Forest = {
  readonly rows: readonly string[]
  // Trees row by row, each row left to right: reading order.
  readonly treeRows: readonly (readonly Point[])[]
}

const Forest = {
  parse: (map: string): Forest => {
    const rows = map.trim().split('\n')
    const treeRows = rows.map((row, y) =>
      [...row].flatMap((cell, x) => {
        if (cell !== tree && cell !== ground) throw new Error(`Unknown map cell: ${cell}`)
        return cell === tree ? [{ x, y }] : []
      }),
    )
    return { rows, treeRows }
  },

  // A corner and a step from it, rather than their sum: the hot loop allocates no new point.
  hasTreeBeyond: (forest: Forest, corner: Point, step: Point): boolean =>
    forest.rows[corner.y + step.y]?.[corner.x + step.x] === tree,

  // The side from one tree to another, turned a quarter, leads to the square's other two corners.
  hasSquareOn: (forest: Forest, from: Point, to: Point): boolean => {
    const across = Point.turnedStep(from, to)
    return Forest.hasTreeBeyond(forest, from, across) && Forest.hasTreeBeyond(forest, to, across)
  },
} as const

const countPairs = <T>(items: readonly T[], isMatch: (first: T, second: T) => boolean): number => {
  let matches = 0
  for (let i = 0; i < items.length; i += 1) {
    for (let j = i + 1; j < items.length; j += 1) {
      if (isMatch(items[i]!, items[j]!)) matches += 1
    }
  }
  return matches
}

// Part 1
// Two trees on one row are the top side of an aligned square: turned, their side points down.
export const countSquares = (map: string): number => {
  const forest = Forest.parse(map)
  return forest.treeRows.reduce(
    (squares, row) =>
      squares + countPairs(row, (left, right) => Forest.hasSquareOn(forest, left, right)),
    0,
  )
}

// Part 2
// Walking a square's sides in one turning direction, exactly one points right and not up:
// counting only that side counts each square once, at any rotation. In reading order, a tree
// that lies right of and not above another always comes after it.
export const countRotatedSquares = (map: string): number => {
  const forest = Forest.parse(map)
  return countPairs(
    forest.treeRows.flat(),
    (from, to) => to.x > from.x && Forest.hasSquareOn(forest, from, to),
  )
}

if (import.meta.filename === process.argv[1]) {
  const input = readFileSync(new URL('../input/day03.txt', import.meta.url), 'utf8')
  console.log('Squares:', countSquares(input))
  console.log('Rotated squares:', countRotatedSquares(input))
}
