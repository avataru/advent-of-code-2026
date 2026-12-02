use std::cmp::Reverse;
use std::env;
use std::time::Instant;

#[derive(Debug, PartialEq)]
enum DataSource {
    Sample,
    Input,
}

const WAYPOINTS: &str = "roygbv";
const START: i64 = 0;

/// The puzzle input after parsing. Change this to whatever suits the day, e.g.
/// `Vec<i64>` or a grid `Vec<Vec<char>>`. If nothing in it borrows from the
/// input text (no `&str` inside), drop the lifetime: `type Data = Vec<i64>;`
type Data<'a> = &'a str;

/// All the preparation both parts share, done once.
fn parse(input: &str) -> Data<'_> {
    input
}

fn part1(data: &str) -> i64 {
    let mut total = 0;
    let mut previous = START;

    for instruction in data.chars() {
        let current = position(instruction);
        total += distance(previous, current);
        previous = current;
    }

    total
}

fn part2(data: &str) -> i64 {
    let mut instructions: Vec<char> = data.chars().collect();
    instructions.sort_by_key(|&c| Reverse(distance(START, position(c))));
    let rearranged: String = instructions.into_iter().collect();
    part1(&rearranged)
}

fn parse_input_source(arg: Option<&str>) -> DataSource {
    match arg {
        Some("s") | Some("sample") => DataSource::Sample,
        _ => DataSource::Input,
    }
}

fn distance(from: i64, to: i64) -> i64 {
    let length = WAYPOINTS.len() as i64;
    if from == to {
        return length;
    }
    (to - from).rem_euclid(length)
}

fn position(c: char) -> i64 {
    WAYPOINTS.find(c).expect("not a waypoint colour") as i64
}

fn main() {
    let first_arg = env::args().nth(1);
    let arg = first_arg.as_deref();
    let input = match parse_input_source(arg) {
        DataSource::Sample => include_str!("../sample.txt"),
        DataSource::Input => include_str!("../input.txt"),
    }
    .trim_end();

    // Timings are only meaningful in release builds: cargo run --release -p dayNN
    let start = Instant::now();
    let data = parse(input);
    let parse_time = start.elapsed();

    let start = Instant::now();
    let result1 = part1(data);
    let part1_time = start.elapsed();

    let start = Instant::now();
    let result2 = part2(data);
    let part2_time = start.elapsed();

    println!("Part 1: {result1}");
    println!("Part 2: {result2}");
    println!("Parse {parse_time:?} | Part 1 {part1_time:?} | Part 2 {part2_time:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1_sample_case_1() {
        assert_eq!(part1("obbvb"), 16);
    }

    #[test]
    fn part_1_sample_case_2() {
        assert_eq!(part1("roygbv"), 11);
    }

    #[test]
    fn part_1_sample_case_3() {
        assert_eq!(part1("vbgyor"), 30);
    }

    #[test]
    fn part_1_sample_case_4() {
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn part_2_sample_case_1() {
        assert_eq!(part2("rybryb"), 32);
    }

    #[test]
    fn part_2_sample_case_2() {
        assert_eq!(part2("vrvbvg"), 33);
    }

    #[test]
    fn part_2_sample_case_3() {
        assert_eq!(part2("groovyyoyo"), 55);
    }

    #[test]
    fn part_2_sample_case_4() {
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }

    #[test]
    fn short_sample_argument() {
        assert_eq!(parse_input_source(Some("s")), DataSource::Sample);
    }

    #[test]
    fn long_sample_argument() {
        assert_eq!(parse_input_source(Some("sample")), DataSource::Sample);
    }

    #[test]
    fn non_sample_argument() {
        assert_eq!(parse_input_source(Some("z")), DataSource::Input);
    }

    #[test]
    fn no_argument() {
        assert_eq!(parse_input_source(None), DataSource::Input);
    }
}
