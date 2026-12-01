//! Std-only benchmark: parses and solves each part repeatedly, then reports the mean.

use std::hint::black_box;
use std::time::{Duration, Instant};

use advent_of_code_2026::day01;

const INPUT: &str = include_str!("../../input/day01.txt");
const WARM_UP: Duration = Duration::from_millis(200);
const MEASURE: Duration = Duration::from_secs(1);

fn bench(name: &str, solve: fn(&[u32]) -> u64) {
    let run = || {
        let ids = day01::parse_ids(black_box(INPUT)).expect("input holds one ID per line");
        black_box(solve(&ids))
    };

    let warm_up_until = Instant::now() + WARM_UP;
    while Instant::now() < warm_up_until {
        run();
    }

    let start = Instant::now();
    let mut samples = 0_u32;
    while start.elapsed() < MEASURE {
        run();
        samples += 1;
    }

    let mean = start.elapsed() / samples;
    println!(
        "{name}: {:.4} ms mean over {samples} samples",
        mean.as_secs_f64() * 1e3
    );
}

fn main() {
    bench("day01 - part 1", day01::product_of_three_most_common_ids);
    bench("day01 - part 2", day01::product_of_three_least_common_ids);
}
