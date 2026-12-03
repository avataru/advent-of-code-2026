use std::env;
use std::time::Instant;

#[derive(Debug, PartialEq)]
enum DataSource {
    Sample,
    Input,
}

#[derive(Clone, Copy)]
enum Alignment {
    Aligned,
    Rotated,
}

/// The puzzle input after parsing.
struct Data<'a> {
    /// Rows of bytes, `b'#'` for a tree.
    grid: Vec<&'a [u8]>,
    /// The `(row, column)` of every tree, in reading order.
    trees: Vec<(i64, i64)>,
}

/// Whether there is a tree at `(r, c)`. Positions outside the grid have none.
fn is_tree(data: &Data, r: i64, c: i64) -> bool {
    let size = data.grid.len() as i64;
    (0..size).contains(&r) && (0..size).contains(&c) && data.grid[r as usize][c as usize] == b'#'
}

/// Counts squares by taking each pair of trees as one edge of a square and
/// checking the other two corners.
fn count_squares(data: &Data, alignment: Alignment) -> i64 {
    let mut squares = 0;

    for (i, &(r1, c1)) in data.trees.iter().enumerate() {
        for &(r2, c2) in &data.trees[i + 1..] {
            let (dr, dc) = (r2 - r1, c2 - c1);

            // Of a square's four edges, walked round it, exactly one points
            // right and level-or-down. Taking only that one counts each
            // square once.
            let counted_edge = match alignment {
                Alignment::Aligned => dc > 0 && dr == 0,
                Alignment::Rotated => dc > 0 && dr >= 0,
            };

            // The edge (dr, dc) turned by 90 degrees leads to the other two corners.
            if counted_edge && is_tree(data, r1 + dc, c1 - dr) && is_tree(data, r2 + dc, c2 - dr) {
                squares += 1;
            }
        }
    }

    squares
}

/// All the preparation both parts share, done once.
fn parse(input: &str) -> Data<'_> {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    debug_assert!(grid.iter().all(|row| row.len() == grid.len()));

    let mut trees = Vec::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            if cell == b'#' {
                trees.push((r as i64, c as i64));
            }
        }
    }

    Data { grid, trees }
}

fn part1(data: &Data) -> i64 {
    count_squares(data, Alignment::Aligned)
}

fn part2(data: &Data) -> i64 {
    count_squares(data, Alignment::Rotated)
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
