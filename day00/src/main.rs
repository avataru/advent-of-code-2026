use std::env;

#[derive(Debug, PartialEq)]
enum DataSource {
    Sample,
    Input,
}

fn part1(input: &str) -> i64 {
    todo!()
}

fn part2(input: &str) -> i64 {
    todo!()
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

    let result1 = part1(data);
    let result2 = part2(data);

    println!("Part 1: {result1}");
    println!("Part 2: {result2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn part_1_sample() {
        assert_eq!(part1(include_str!("../sample.txt").trim_end()), 0); // TODO: answer from the puzzle text
    }

    #[test]
    #[ignore]
    fn part_2_sample() {
        assert_eq!(part2(include_str!("../sample.txt").trim_end()), 0); // TODO: answer from the puzzle text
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
