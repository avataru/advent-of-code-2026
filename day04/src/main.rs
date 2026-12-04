use std::env;
use std::time::Instant;

#[derive(Debug, PartialEq)]
enum DataSource {
    Sample,
    Input,
}

/// The puzzle input after parsing. Change this to whatever suits the day, e.g.
/// `Vec<i64>` or a grid `Vec<Vec<char>>`. If nothing in it borrows from the
/// input text (no `&str` inside), drop the lifetime: `type Data = Vec<i64>;`
type Data<'a> = Vec<&'a str>;

/// All the preparation both parts share, done once.
fn parse(input: &str) -> Data<'_> {
    input.lines().collect()
}

fn least_instructions(barcode: &str) -> i64 {
    let bytes = barcode.as_bytes();
    (1..=bytes.len())
        .find(|&k| fits(bytes, k))
        .map_or(0, |k| k as i64)
}

fn fits(bytes: &[u8], k: usize) -> bool {
    let mut chunks = bytes.chunks(k);
    let Some(first) = chunks.next() else {
        return true;                                // empty barcode
    };
    let mut template = first.to_vec();

    for chunk in chunks {
        for (slot, &c) in template.iter_mut().zip(chunk) {
            match (*slot, c) {
                (_, b'?') => {}                     // unreadable: decides nothing
                (b'?', _) => *slot = c,             // fill in
                (s, c) if s != c => return false,
                _ => {}                             // same color
            }
        }
    }
    true
}

fn part1(data: &Data) -> i64 {
    data.iter().map(|barcode| least_instructions(barcode)).sum()
}

fn part2(data: &Data) -> i64 {
    least_instructions(&data.concat())
}

fn parse_input_source(arg: Option<&str>) -> DataSource {
    match arg {
        Some("s") | Some("sample") => DataSource::Sample,
        _ => DataSource::Input,
    }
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
    let result1 = part1(&data);
    let part1_time = start.elapsed();

    let start = Instant::now();
    let result2 = part2(&data);
    let part2_time = start.elapsed();

    println!("Part 1: {result1}");
    println!("Part 2: {result2}");
    println!("Parse {parse_time:?} | Part 1 {part1_time:?} | Part 2 {part2_time:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Data<'static> {
        parse(include_str!("../sample.txt").trim_end())
    }

    #[test]
    fn part_1_sample_1() {
        assert_eq!(least_instructions("rgbrgbrgbr"), 3);
    }

    #[test]
    fn part_1_sample_2() {
        assert_eq!(least_instructions("?rv"), 2);
    }

    #[test]
    fn part_1_sample_3() {
        assert_eq!(least_instructions("o??v???y"), 5);
    }

    #[test]
    fn part_1_sample_4() {
        assert_eq!(least_instructions("??bg?v??"), 4);
    }

    #[test]
    fn part_1_sample_5() {
        assert_eq!(least_instructions("??b?????"), 1);
    }

    #[test]
    fn part_1_sample_6() {
        assert_eq!(least_instructions("???"), 1);
    }

    #[test]
    fn part_1_sample() {
        assert_eq!(part1(&sample()), 31);
    }

    #[test]
    fn part_2_sample() {
        assert_eq!(part2(&sample()), 16);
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
