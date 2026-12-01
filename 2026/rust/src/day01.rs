use std::cmp::Reverse;
use std::collections::HashMap;
use std::num::ParseIntError;

/// Parses one container ID per line.
///
/// # Errors
///
/// Returns an error when a line is not an unsigned integer.
pub fn parse_ids(input: &str) -> Result<Vec<u32>, ParseIntError> {
    input.lines().map(str::parse).collect()
}

/// Distinct IDs, most common first; equally common IDs are ordered by ID.
#[must_use]
pub fn ids_by_occurrence(ids: &[u32]) -> Vec<u32> {
    let mut counts: HashMap<u32, usize> = HashMap::new();
    for &id in ids {
        *counts.entry(id).or_default() += 1;
    }

    let mut ranked: Vec<(u32, usize)> = counts.into_iter().collect();
    ranked.sort_unstable_by_key(|&(id, count)| (Reverse(count), id));
    ranked.into_iter().map(|(id, _)| id).collect()
}

fn product<'a>(ids: impl Iterator<Item = &'a u32>) -> u64 {
    ids.copied().map(u64::from).product()
}

/// Part 1.
#[must_use]
pub fn product_of_three_most_common_ids(ids: &[u32]) -> u64 {
    product(ids_by_occurrence(ids).iter().take(3))
}

/// Part 2.
#[must_use]
pub fn product_of_three_least_common_ids(ids: &[u32]) -> u64 {
    product(ids_by_occurrence(ids).iter().rev().take(3))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../input/day01-example.txt");
    const INPUT: &str = include_str!("../../input/day01.txt");

    #[test]
    fn parses_one_id_per_line_ignoring_a_trailing_newline() {
        assert_eq!(parse_ids("57\n55\n57\n"), Ok(vec![57, 55, 57]));
    }

    #[test]
    fn rejects_a_line_that_is_not_a_number() {
        assert!(parse_ids("57\nfive\n").is_err());
    }

    #[test]
    fn orders_distinct_ids_from_most_to_least_common() {
        assert_eq!(ids_by_occurrence(&[1, 3, 2, 3, 2, 3]), vec![3, 2, 1]);
    }

    #[test]
    fn part_1_works_with_example_input() {
        let ids = parse_ids(EXAMPLE).unwrap();
        assert_eq!(product_of_three_most_common_ids(&ids), 186_276);
    }

    #[test]
    fn part_1_works_with_real_input() {
        let ids = parse_ids(INPUT).unwrap();
        assert_eq!(product_of_three_most_common_ids(&ids), 239_018_234);
    }

    #[test]
    fn part_2_works_with_example_input() {
        let ids = parse_ids(EXAMPLE).unwrap();
        assert_eq!(product_of_three_least_common_ids(&ids), 193_050);
    }

    #[test]
    fn part_2_works_with_real_input() {
        let ids = parse_ids(INPUT).unwrap();
        assert_eq!(product_of_three_least_common_ids(&ids), 136_246_968);
    }
}
