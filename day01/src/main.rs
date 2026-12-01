use std::collections::HashMap;
use std::env;
use std::time::Instant;

#[derive(Debug, PartialEq)]
enum DataSource {
    Sample,
    Input,
}

type Data<'a> = HashMap<&'a str, usize>;

fn parse(input: &str) -> Data<'_> {
    let mut ids = HashMap::new();

    for id in input.lines() {
        ids.entry(id).and_modify(|count| *count += 1).or_insert(1);
    }

    ids
}

fn part1(ids: &Data) -> i64 {
    let mut sorted: Vec<_> = ids.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));
    sorted.truncate(3);

    let mut product = 1;

    for (id, _) in sorted {
        product = product * id.to_string().parse::<i64>().unwrap();
    }

    return product;
}

fn part2(ids: &Data) -> i64 {
    let mut sorted: Vec<_> = ids.iter().collect();
    sorted.sort_by(|a, b| a.1.cmp(b.1));
    sorted.truncate(3);

    let mut product = 1;

    for (id, _) in sorted {
        product = product * id.to_string().parse::<i64>().unwrap();
    }

    return product;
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
    let data = match parse_input_source(arg) {
        DataSource::Sample => include_str!("../sample.txt"),
        DataSource::Input => include_str!("../input.txt"),
    }
    .trim_end();

    // Timings are only meaningful in release builds: cargo run --release -p day01
    let start = Instant::now();
    let parsed = parse(data);
    let parse_time = start.elapsed();

    let start = Instant::now();
    let result1 = part1(&parsed);
    let part1_time = start.elapsed();

    let start = Instant::now();
    let result2 = part2(&parsed);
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
    fn part_1_sample() {
        assert_eq!(part1(&sample()), 186276);
    }

    #[test]
    fn part_2_sample() {
        assert_eq!(part2(&sample()), 193050);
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
