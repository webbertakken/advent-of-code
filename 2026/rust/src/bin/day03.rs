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

fn main() {
    let map = include_str!("../../../input/day03.txt");
    println!("Squares: {}", count_squares(map));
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

    /// Run with `cargo test --release -- --ignored --nocapture`.
    #[test]
    #[ignore = "benchmark"]
    fn benchmark() {
        use std::hint::black_box;
        use std::time::{Duration, Instant};

        let run = || black_box(count_squares(black_box(INPUT)));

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
            "day03 - part 1: {:.4} ms mean over {samples} samples",
            mean.as_secs_f64() * 1e3
        );
    }
}
