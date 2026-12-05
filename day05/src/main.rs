use std::collections::{HashSet, VecDeque};
use std::env;
use std::time::Instant;

const MAX_DISPLAY: i64 = 9999;

#[derive(Debug, PartialEq)]
enum DataSource {
    Sample,
    Input,
}

#[derive(Debug)]
enum Button {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace { from: char, to: char },
    Octal,
    Backspace,
}

/// The puzzle input after parsing. Change this to whatever suits the day, e.g.
/// `Vec<i64>` or a grid `Vec<Vec<char>>`. If nothing in it borrows from the
/// input text (no `&str` inside), drop the lifetime: `type Data = Vec<i64>;`
type Data = Vec<Button>;

/// All the preparation both parts share, done once.
fn parse(input: &str) -> Data {
    input.split_whitespace().map(parse_button).collect()
}

#[allow(clippy::iter_nth_zero)]
fn parse_button(label: &str) -> Button {
    let label = label.trim_matches(['[', ']']);
    match label {
        "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => {
            Button::Append(label.parse::<i64>().unwrap())
        }
        _ if label.starts_with('*') => Button::Multiply(label[1..2].parse().unwrap()),
        _ if label.starts_with('/') => Button::Divide(label[1..2].parse().unwrap()),
        _ if label.contains("->") => Button::Replace {
            from: label.chars().nth(0).unwrap(),
            to: label.chars().nth(3).unwrap(),
        },
        "oct" => Button::Octal,
        "bksp" => Button::Backspace,
        _ => panic!("Unknown button type: {label}"),
    }
}

fn push_button(display: i64, button: &Button) -> i64 {
    match button {
        Button::Append(n) => display * 10 + n,
        Button::Multiply(n) => display * n,
        Button::Divide(n) => display / n,
        Button::Replace { from, to } => display
            .to_string()
            .replace(*from, &to.to_string())
            .parse()
            .unwrap(),
        Button::Octal => format!("{display:o}").parse().unwrap(),
        Button::Backspace => display / 10,
    }
}

/// Sum of every distinct value reachable from 0 in at most `max_presses`
/// presses, where a press that would go above `max_display` does nothing.
fn reachable_sum(data: &Data, max_presses: usize, max_display: i64) -> i64 {
    let mut seen = HashSet::from([0]);
    // Breadth-first: values leave the queue in order of press count, so each
    // value is first seen with the fewest presses that reach it. A stack
    // (depth-first) could first see a value on its last allowed press and then
    // never explore it from an earlier, cheaper path.
    let mut queue = VecDeque::from([(0, 0)]);

    while let Some((display, presses)) = queue.pop_front() {
        if presses == max_presses {
            continue;
        }
        for button in data {
            let next = push_button(display, button);
            // `insert` returns true only for a value not seen before.
            if next <= max_display && seen.insert(next) {
                queue.push_back((next, presses + 1));
            }
        }
    }

    seen.iter().sum()
}

fn part1(data: &Data) -> i64 {
    reachable_sum(data, 3, i64::MAX)
}

fn part2(data: &Data) -> i64 {
    reachable_sum(data, usize::MAX, MAX_DISPLAY)
}

fn parse_input_source(arg: Option<&str>) -> DataSource {
    match arg {
        Some("s" | "sample") => DataSource::Sample,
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

    fn sample() -> Data {
        parse(include_str!("../sample.txt").trim_end())
    }

    #[test]
    fn part_1_sample() {
        assert_eq!(part1(&sample()), 4268);
    }

    #[test]
    fn push_append_button() {
        assert_eq!(push_button(0, &Button::Append(1)), 1);
        assert_eq!(push_button(3, &Button::Append(1)), 31);
    }

    #[test]
    fn push_multiply_button() {
        assert_eq!(push_button(0, &Button::Multiply(1)), 0);
        assert_eq!(push_button(1, &Button::Multiply(1)), 1);
        assert_eq!(push_button(3, &Button::Multiply(1)), 3);
        assert_eq!(push_button(3, &Button::Multiply(4)), 12);
    }

    #[test]
    fn push_divide_button() {
        assert_eq!(push_button(3, &Button::Divide(1)), 3);
        assert_eq!(push_button(9, &Button::Divide(3)), 3);
    }

    #[test]
    fn push_replace_button() {
        assert_eq!(
            push_button(101, &Button::Replace { from: '1', to: '3' }),
            303
        );
        assert_eq!(
            push_button(131, &Button::Replace { from: '1', to: '0' }),
            30
        );
    }

    #[test]
    fn push_octal_button() {
        assert_eq!(push_button(123, &Button::Octal), 173);
        assert_eq!(push_button(173, &Button::Octal), 255);
    }

    #[test]
    fn push_backspace_button() {
        assert_eq!(push_button(123, &Button::Backspace), 12);
        assert_eq!(push_button(5, &Button::Backspace), 0);
    }

    #[test]
    fn part_2_sample() {
        assert_eq!(part2(&sample()), 35332647);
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
