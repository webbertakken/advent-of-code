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

if (import.meta.filename === process.argv[1]) {
  const input = readFileSync(new URL('../input/day03.txt', import.meta.url), 'utf8')
  console.log('Squares:', countSquares(input))
}
