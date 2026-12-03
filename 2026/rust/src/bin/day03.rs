use std::ops::{Add, Sub};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Point {
    x: isize,
    y: isize,
}

impl Point {
    /// A quarter turn, clockwise on screen: right becomes down.
    fn turned(self) -> Self {
        Self {
            x: -self.y,
            y: self.x,
        }
    }
}

impl Add for Point {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Sub for Point {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct UnknownCell(char);

const TREE: u8 = b'#';

/// Borrows the map's rows rather than copying them: parsing is most of part 1's time.
struct Forest<'map> {
    rows: Vec<&'map [u8]>,
    /// Trees row by row, each row left to right: reading order.
    tree_rows: Vec<Vec<Point>>,
}

impl<'map> TryFrom<&'map str> for Forest<'map> {
    type Error = UnknownCell;

    fn try_from(map: &'map str) -> Result<Self, Self::Error> {
        let map = map.trim();
        if let Some(unknown) = map
            .lines()
            .flat_map(str::chars)
            .find(|&cell| !matches!(cell, '#' | '.'))
        {
            return Err(UnknownCell(unknown));
        }
        let rows: Vec<&[u8]> = map.lines().map(str::as_bytes).collect();
        let tree_rows = (0..)
            .zip(&rows)
            .map(|(y, row)| {
                (0..)
                    .zip(row.iter())
                    .filter(|&(_, &cell)| cell == TREE)
                    .map(|(x, _)| Point { x, y })
                    .collect()
            })
            .collect();
        Ok(Self { rows, tree_rows })
    }
}

impl Forest<'_> {
    fn has_tree(&self, Point { x, y }: Point) -> bool {
        let cell = usize::try_from(y)
            .ok()
            .and_then(|y| self.rows.get(y))
            .zip(usize::try_from(x).ok())
            .and_then(|(row, x)| row.get(x));
        cell == Some(&TREE)
    }

    /// The side from one tree to another, turned a quarter, leads to the square's other two corners.
    fn has_square_on(&self, from: Point, to: Point) -> bool {
        let across = (to - from).turned();
        self.has_tree(from + across) && self.has_tree(to + across)
    }
}

/// Every unordered pair, each once, in the order of the slice.
fn pairs<T: Copy>(items: &[T]) -> impl Iterator<Item = (T, T)> + '_ {
    items
        .iter()
        .enumerate()
        .flat_map(|(i, &first)| items[i + 1..].iter().map(move |&second| (first, second)))
}

/// Part 1.
///
/// Two trees on one row are the top side of an aligned square: turned, their side points down.
///
/// # Errors
///
/// Returns an error when the map holds a cell that is neither tree nor ground.
fn count_squares(map: &str) -> Result<usize, UnknownCell> {
    let forest = Forest::try_from(map)?;
    Ok(forest
        .tree_rows
        .iter()
        .map(|row| {
            pairs(row)
                .filter(|&(left, right)| forest.has_square_on(left, right))
                .count()
        })
        .sum())
}

/// Part 2.
///
/// Walking a square's sides in one turning direction, exactly one points right and not up:
/// counting only that side counts each square once, at any rotation. In reading order, a tree
/// that lies right of and not above another always comes after it.
///
/// # Errors
///
/// Returns an error when the map holds a cell that is neither tree nor ground.
fn count_rotated_squares(map: &str) -> Result<usize, UnknownCell> {
    let forest = Forest::try_from(map)?;
    let trees = forest.tree_rows.concat();
    Ok(pairs(&trees)
        .filter(|&(from, to)| to.x > from.x && forest.has_square_on(from, to))
        .count())
}

fn main() -> Result<(), UnknownCell> {
    let map = include_str!("../../../input/day03.txt");
    println!("Squares: {}", count_squares(map)?);
    println!("Rotated squares: {}", count_rotated_squares(map)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../../input/day03-example.txt");
    const INPUT: &str = include_str!("../../../input/day03.txt");

    fn map(rows: &[&str]) -> String {
        rows.join("\n")
    }

    #[test]
    fn finds_one_square_in_each_example() {
        for rows in [
            ["#...#", ".....", ".....", ".....", "#...#"],
            [".#..#", ".....", ".....", ".#..#", "....."],
            [".....", ".....", ".##..", ".##..", "....."],
            ["#.###", ".##.#", "##.##", ".#.#.", ".##.#"],
        ] {
            assert_eq!(count_squares(&map(&rows)), Ok(1), "{rows:?}");
        }
    }

    #[test]
    fn finds_two_squares_in_each_example() {
        for rows in [
            &["#..#", ".##.", ".##.", "#..#"][..],
            &["#...#", ".....", "..#.#", ".....", "#.#.#"],
            &[
                "#...#..", ".......", "..#...#", ".......", "#...#..", ".......", "..#...#",
            ],
            &[".##..", ".##.#", ".....", "#.##.", "..##."],
        ] {
            assert_eq!(count_squares(&map(rows)), Ok(2), "{rows:?}");
        }
    }

    #[test]
    fn finds_four_small_squares_and_one_large() {
        assert_eq!(count_squares(EXAMPLE), Ok(5));
    }

    #[test]
    fn finds_30_squares_in_a_full_forest() {
        assert_eq!(count_squares(&map(&["#####"; 5])), Ok(30));
    }

    #[test]
    fn ignores_a_trailing_newline() {
        assert_eq!(count_squares("##\n##\n"), Ok(1));
    }

    #[test]
    fn finds_nothing_in_an_empty_map() {
        assert_eq!(count_squares("\n"), Ok(0));
    }

    #[test]
    fn rejects_an_unknown_map_cell() {
        assert_eq!(count_squares("#.\n.x"), Err(UnknownCell('x')));
    }

    #[test]
    fn part_1_works_with_real_input() {
        assert_eq!(count_squares(INPUT), Ok(405));
    }

    #[test]
    fn part_2_finds_one_square_in_each_example() {
        for rows in [
            &["#...#", ".....", ".....", ".....", "#...#"][..],
            &[".#...", "....#", ".....", "#....", "...#."],
            &["..#..", ".....", "#...#", ".....", "..#.."],
            &[
                "....#..", ".......", "#......", ".......", "......#", ".......", "..#....",
            ],
        ] {
            assert_eq!(count_rotated_squares(&map(rows)), Ok(1), "{rows:?}");
        }
    }

    #[test]
    fn part_2_finds_four_small_squares_a_medium_and_a_large_one() {
        for rows in [
            [
                "#..#..#", ".......", ".......", "#..#..#", ".......", ".......", "#..#..#",
            ],
            [
                "..#....", "....#..", ".#....#", "...#...", "#....#.", "..#....", "....#..",
            ],
        ] {
            assert_eq!(count_rotated_squares(&map(&rows)), Ok(6), "{rows:?}");
        }
    }

    #[test]
    fn part_2_finds_the_rotated_squares_hidden_among_aligned_ones() {
        let rows = ["#.###", ".##.#", "##.##", ".#.#.", ".##.#"];
        assert_eq!(count_rotated_squares(&map(&rows)), Ok(5));
    }

    #[test]
    fn part_2_finds_196_squares_in_a_full_forest() {
        assert_eq!(count_rotated_squares(&map(&["#######"; 7])), Ok(196));
    }

    #[test]
    fn part_2_finds_nothing_in_an_empty_map() {
        assert_eq!(count_rotated_squares("\n"), Ok(0));
    }

    #[test]
    fn part_2_rejects_an_unknown_map_cell() {
        assert_eq!(count_rotated_squares("#.\n.x"), Err(UnknownCell('x')));
    }

    #[test]
    fn part_2_works_with_real_input() {
        assert_eq!(count_rotated_squares(INPUT), Ok(2433));
    }

    /// Run with `cargo test --release -- --ignored --nocapture`.
    #[test]
    #[ignore = "benchmark"]
    fn benchmark() {
        use std::hint::black_box;
        use std::time::{Duration, Instant};

        let measure = |name: &str, solve: fn(&str) -> Result<usize, UnknownCell>| {
            let run = || black_box(solve(black_box(INPUT)).unwrap());

            let warm_up_until = Instant::now() + Duration::from_millis(200);
            while Instant::now() < warm_up_until {
                run();
            }

            let start = Instant::now();
            let mut samples = 0_u32;
            while start.elapsed() < Duration::from_secs(1) {
                run();
                samples += 1;
            }

            let mean = start.elapsed() / samples;
            println!(
                "day03 - {name}: {:.4} ms mean over {samples} samples",
                mean.as_secs_f64() * 1e3
            );
        };

        measure("part 1", count_squares);
        measure("part 2", count_rotated_squares);
    }
}
