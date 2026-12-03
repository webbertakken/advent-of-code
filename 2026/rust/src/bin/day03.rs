const TREE: u8 = b'#';

/// A square is two trees on one row whose gap is repeated, straight down, by two more trees.
fn count_squares(map: &str) -> usize {
    let rows: Vec<&[u8]> = map.trim().lines().map(str::as_bytes).collect();
    let is_tree = |y: usize, x: usize| rows.get(y).and_then(|row| row.get(x)) == Some(&TREE);

    rows.iter()
        .enumerate()
        .map(|(y, row)| {
            let trees: Vec<usize> = (0..row.len()).filter(|&x| row[x] == TREE).collect();
            trees
                .iter()
                .enumerate()
                .flat_map(|(i, &left)| trees[i + 1..].iter().map(move |&right| (left, right)))
                .filter(|&(left, right)| {
                    let bottom = y + right - left;
                    is_tree(bottom, left) && is_tree(bottom, right)
                })
                .count()
        })
        .sum()
}

/// Part 2.
///
/// Walking a square's edges in one turning direction, exactly one edge points right and not up:
/// counting only that edge counts each square once, at any rotation.
fn count_rotated_squares(map: &str) -> usize {
    let rows: Vec<&[u8]> = map.trim().lines().map(str::as_bytes).collect();
    let is_tree = |x: isize, y: isize| {
        usize::try_from(y)
            .ok()
            .zip(usize::try_from(x).ok())
            .and_then(|(y, x)| rows.get(y)?.get(x))
            == Some(&TREE)
    };
    let trees: Vec<(isize, isize)> = rows
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, &cell)| cell == TREE)
                .map(move |(x, _)| (x.cast_signed(), y.cast_signed()))
        })
        .collect();

    // In reading order, a tree that lies right of and not above another always comes after it.
    trees
        .iter()
        .enumerate()
        .flat_map(|(i, &from)| trees[i + 1..].iter().map(move |&to| (from, to)))
        .filter(|&((from_x, from_y), (to_x, to_y))| {
            let (dx, dy) = (to_x - from_x, to_y - from_y);
            dx > 0 && is_tree(from_x - dy, from_y + dx) && is_tree(to_x - dy, to_y + dx)
        })
        .count()
}

fn main() {
    let map = include_str!("../../../input/day03.txt");
    println!("Squares: {}", count_squares(map));
    println!("Rotated squares: {}", count_rotated_squares(map));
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
            assert_eq!(count_squares(&map(&rows)), 1, "{rows:?}");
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
            assert_eq!(count_squares(&map(rows)), 2, "{rows:?}");
        }
    }

    #[test]
    fn finds_four_small_squares_and_one_large() {
        assert_eq!(count_squares(EXAMPLE), 5);
    }

    #[test]
    fn finds_30_squares_in_a_full_forest() {
        assert_eq!(count_squares(&map(&["#####"; 5])), 30);
    }

    #[test]
    fn ignores_a_trailing_newline() {
        assert_eq!(count_squares("##\n##\n"), 1);
    }

    #[test]
    fn finds_nothing_in_an_empty_map() {
        assert_eq!(count_squares("\n"), 0);
    }

    #[test]
    fn part_1_works_with_real_input() {
        assert_eq!(count_squares(INPUT), 405);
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
            assert_eq!(count_rotated_squares(&map(rows)), 1, "{rows:?}");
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
            assert_eq!(count_rotated_squares(&map(&rows)), 6, "{rows:?}");
        }
    }

    #[test]
    fn part_2_finds_the_rotated_squares_hidden_among_aligned_ones() {
        let rows = ["#.###", ".##.#", "##.##", ".#.#.", ".##.#"];
        assert_eq!(count_rotated_squares(&map(&rows)), 5);
    }

    #[test]
    fn part_2_finds_196_squares_in_a_full_forest() {
        assert_eq!(count_rotated_squares(&map(&["#######"; 7])), 196);
    }

    #[test]
    fn part_2_finds_nothing_in_an_empty_map() {
        assert_eq!(count_rotated_squares("\n"), 0);
    }

    #[test]
    fn part_2_works_with_real_input() {
        assert_eq!(count_rotated_squares(INPUT), 2433);
    }

    /// Run with `cargo test --release -- --ignored --nocapture`.
    #[test]
    #[ignore = "benchmark"]
    fn benchmark() {
        use std::hint::black_box;
        use std::time::{Duration, Instant};

        let measure = |name: &str, solve: fn(&str) -> usize| {
            let run = || black_box(solve(black_box(INPUT)));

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
