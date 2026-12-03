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
type Data<'a> = Vec<&'a [u8]>;

/// All the preparation both parts share, done once.
fn parse(input: &str) -> Data<'_> {
    input.lines().map(str::as_bytes).collect()
}

fn part1(data: &Data) -> i64 {
    debug_assert!(data.iter().all(|row| row.len() == data.len()));
    let mut squares = 0;
    let grid_size = data.len();

    for size in 1..grid_size {
        squares += find_aligned_size(data, size);
    }

    squares
}

fn find_aligned_size(data: &Data, size: usize) -> i64 {
    let mut squares = 0;
    let grid_size = data.len();
    let max_position = grid_size - size;

    for r in 0..max_position {
        for c in 0..max_position {
            if check_position(data, r, c)
                && check_position(data, r, c + size)
                && check_position(data, r + size, c)
                && check_position(data, r + size, c + size)
            {
                squares += 1;
            }
        }
    }

    squares
}

fn find_size(data: &Data, size: usize) -> i64 {
    let mut squares = 0;
    let grid_size = data.len();
    let max_position = grid_size - size;

    for r in 0..max_position {
        for c in 0..max_position {
            for m in 0..size {
                if check_position(data, r, c + m)
                    && check_position(data, r + m, c + size)
                    && check_position(data, r + size - m, c)
                    && check_position(data, r + size, c + size - m)
                {
                    squares += 1;
                }
            }
        }
    }

    squares
}

fn check_position(data: &Data, r: usize, c: usize) -> bool {
    data[r][c] == b'#'
}

fn part2(data: &Data) -> i64 {
    debug_assert!(data.iter().all(|row| row.len() == data.len()));
    let mut squares = 0;
    let grid_size = data.len();

    for size in 1..grid_size {
        squares += find_size(data, size);
    }

    squares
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

    /// Turns a grid written inline into puzzle input. Each line is trimmed and
    /// blank lines are dropped, so the grids below can be indented like code.
    fn unindent(grid: &str) -> String {
        grid.lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Runs part 1 on a grid written inline.
    fn part1_of(grid: &str) -> i64 {
        part1(&parse(&unindent(grid)))
    }

    /// Runs part 2 on a grid written inline.
    fn part2_of(grid: &str) -> i64 {
        part2(&parse(&unindent(grid)))
    }

    #[test]
    fn one_square_corners() {
        let grid = r"
            #...#
            .....
            .....
            .....
            #...#
        ";
        assert_eq!(part1_of(grid), 1);
    }

    #[test]
    fn one_square_offset() {
        let grid = r"
            .#..#
            .....
            .....
            .#..#
            .....
        ";
        assert_eq!(part1_of(grid), 1);
    }

    #[test]
    fn one_square_smallest() {
        let grid = r"
            .....
            .....
            .##..
            .##..
            .....
        ";
        assert_eq!(part1_of(grid), 1);
    }

    #[test]
    fn one_square_busy() {
        let grid = r"
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
        ";
        assert_eq!(part1_of(grid), 1);
    }

    #[test]
    fn two_squares_nested() {
        let grid = r"
            #..#
            .##.
            .##.
            #..#
        ";
        assert_eq!(part1_of(grid), 2);
    }

    #[test]
    fn two_squares_sharing_a_corner() {
        let grid = r"
            #...#
            .....
            ..#.#
            .....
            #.#.#
        ";
        assert_eq!(part1_of(grid), 2);
    }

    #[test]
    fn two_squares_wide() {
        let grid = r"
            #...#..
            .......
            ..#...#
            .......
            #...#..
            .......
            ..#...#
        ";
        assert_eq!(part1_of(grid), 2);
    }

    #[test]
    fn two_squares_separate() {
        let grid = r"
            .##..
            .##.#
            .....
            #.##.
            ..##.
        ";
        assert_eq!(part1_of(grid), 2);
    }

    #[test]
    fn five_squares() {
        let grid = r"
            #.#.#
            .....
            #.#.#
            .....
            #.#.#
        ";
        assert_eq!(part1_of(grid), 5);
    }

    #[test]
    fn thirty_squares() {
        let grid = r"
            #####
            #####
            #####
            #####
            #####
        ";
        assert_eq!(part1_of(grid), 30);
    }

    #[test]
    fn part2_one_square_aligned() {
        let grid = r"
            #...#
            .....
            .....
            .....
            #...#
        ";
        assert_eq!(part2_of(grid), 1);
    }

    #[test]
    fn part2_one_square_tilted() {
        let grid = r"
            .#...
            ....#
            .....
            #....
            ...#.
        ";
        assert_eq!(part2_of(grid), 1);
    }

    #[test]
    fn part2_one_square_diamond() {
        let grid = r"
            ..#..
            .....
            #...#
            .....
            ..#..
        ";
        assert_eq!(part2_of(grid), 1);
    }

    #[test]
    fn part2_one_square_wide() {
        let grid = r"
            ....#..
            .......
            #......
            .......
            ......#
            .......
            ..#....
        ";
        assert_eq!(part2_of(grid), 1);
    }

    #[test]
    fn part2_six_squares_aligned() {
        let grid = r"
            #..#..#
            .......
            .......
            #..#..#
            .......
            .......
            #..#..#
        ";
        assert_eq!(part2_of(grid), 6);
    }

    #[test]
    fn part2_six_squares_tilted() {
        let grid = r"
            ..#....
            ....#..
            .#....#
            ...#...
            #....#.
            ..#....
            ....#..
        ";
        assert_eq!(part2_of(grid), 6);
    }

    #[test]
    fn part2_five_squares_busy() {
        let grid = r"
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
        ";
        assert_eq!(part2_of(grid), 5);
    }

    #[test]
    fn part2_full_grid() {
        let grid = r"
            #######
            #######
            #######
            #######
            #######
            #######
            #######
        ";
        assert_eq!(part2_of(grid), 196);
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
