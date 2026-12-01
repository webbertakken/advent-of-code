use std::num::ParseIntError;

use advent_of_code_2026::day01;

fn main() -> Result<(), ParseIntError> {
    let ids = day01::parse_ids(include_str!("../../../input/day01.txt"))?;

    println!(
        "Product of the three most common IDs: {}",
        day01::product_of_three_most_common_ids(&ids)
    );
    println!(
        "Product of the three least common IDs: {}",
        day01::product_of_three_least_common_ids(&ids)
    );

    Ok(())
}
