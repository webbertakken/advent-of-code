const WAYPOINT_COLOURS: &[u8; 6] = b"roygbv";

#[derive(Debug, PartialEq, Eq)]
struct UnknownColour(char);

fn index_of(colour: u8) -> Result<usize, UnknownColour> {
    WAYPOINT_COLOURS
        .iter()
        .position(|&c| c == colour)
        .ok_or(UnknownColour(char::from(colour)))
}

/// The robot always moves forward, so reaching its own colour takes a full cycle.
fn distance_between(from: u8, to: u8) -> Result<usize, UnknownColour> {
    let cycle = WAYPOINT_COLOURS.len();
    Ok((index_of(to)? + cycle - index_of(from)? - 1) % cycle + 1)
}

/// Part 1.
///
/// # Errors
///
/// Returns an error when the program holds a colour that is not a waypoint.
fn distance_travelled(program: &str) -> Result<usize, UnknownColour> {
    let mut position = WAYPOINT_COLOURS[0];
    let mut distance = 0;
    for colour in program.trim().bytes() {
        distance += distance_between(position, colour)?;
        position = colour;
    }
    Ok(distance)
}

fn main() -> Result<(), UnknownColour> {
    let program = include_str!("../../../input/day02.txt");
    println!("Distance travelled: {}", distance_travelled(program)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = include_str!("../../../input/day02.txt");

    #[test]
    fn moves_1_to_the_waypoint_directly_ahead() {
        assert_eq!(distance_between(b'r', b'o'), Ok(1));
    }

    #[test]
    fn moves_a_full_cycle_of_6_to_the_same_colour() {
        assert_eq!(distance_between(b'r', b'r'), Ok(6));
    }

    #[test]
    fn wraps_around_past_violet() {
        assert_eq!(distance_between(b'b', b'o'), Ok(3));
    }

    #[test]
    fn travels_the_example_programs() {
        for (program, distance) in [
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ] {
            assert_eq!(distance_travelled(program), Ok(distance), "{program}");
        }
    }

    #[test]
    fn ignores_a_trailing_newline() {
        assert_eq!(distance_travelled("obbvb\n"), Ok(16));
    }

    #[test]
    fn rejects_an_unknown_colour() {
        assert_eq!(distance_travelled("ox"), Err(UnknownColour('x')));
    }

    #[test]
    fn part_1_works_with_real_input() {
        assert_eq!(distance_travelled(INPUT), Ok(3697));
    }

    /// Run with `cargo test --release -- --ignored --nocapture`.
    #[test]
    #[ignore = "benchmark"]
    fn benchmark() {
        use std::hint::black_box;
        use std::time::{Duration, Instant};

        let run = || black_box(distance_travelled(black_box(INPUT)).unwrap());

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
            "day02 - part 1: {:.4} ms mean over {samples} samples",
            mean.as_secs_f64() * 1e3
        );
    }
}
