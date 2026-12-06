use std::collections::hash_map::Entry;
use std::collections::{HashMap, VecDeque};
use std::env;
use std::time::Instant;

type Pos = (i64, i64);
type Distances = HashMap<i64, usize>;

const TARGET_ID: i64 = 2026;
const ANCHORS: [(i64, Pos); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

const SAMPLE_TARGET_ID: i64 = 7;
const SAMPLE_ANCHORS: [(i64, Pos); 3] = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];

#[derive(Debug, PartialEq)]
enum DataSource {
    Sample,
    Input,
}

/// Light ID → IDs of the lights it is directly wired to (both directions).
type Data = HashMap<i64, Vec<i64>>;

/// All the preparation both parts share, done once.
fn parse(input: &str) -> Data {
    let mut map = Data::new();
    for line in input.lines() {
        let (id, connections) = line.split_once('-').unwrap();
        let id = id.parse().unwrap();
        for connection in connections.split(',').map(|c| c.parse().unwrap()) {
            map.entry(id).or_default().push(connection);
            map.entry(connection).or_default().push(id);
        }
    }
    map
}

/// Hop distance (BFS) from `start` to every light at most `depth` hops away.
/// Lights further away are not in the result.
fn distances(data: &Data, start: i64, depth: usize) -> Distances {
    let mut visited = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([(start, 0)]);

    while let Some((node, distance)) = queue.pop_front() {
        if distance < depth {
            for &neighbor in &data[&node] {
                if let Entry::Vacant(slot) = visited.entry(neighbor) {
                    slot.insert(distance + 1);
                    queue.push_back((neighbor, distance + 1));
                }
            }
        }
    }

    visited
}

fn corner_distances(data: &Data, depth: usize) -> (Distances, Distances) {
    let grid_side = data.len().isqrt();
    assert_eq!(
        grid_side * grid_side,
        data.len(),
        "lights don't form a square grid"
    );

    let first_corner_id = data
        .iter()
        .find(|(_, connections)| connections.len() == 2)
        .map(|(&id, _)| id)
        .expect("No corner found");
    let from_first_corner = distances(data, first_corner_id, depth);

    let second_corner_id = from_first_corner
        .iter()
        .find(|&(&id, &distance)| distance == grid_side - 1 && data[&id].len() == 2)
        .map(|(&id, _)| id)
        .expect("No adjacent corner found");
    let from_second_corner = distances(data, second_corner_id, depth);

    (from_first_corner, from_second_corner)
}

fn grid_position(id: i64, grid_side: usize, from_a: &Distances, from_b: &Distances) -> Pos {
    let distance_a = from_a[&id] as i64;
    let distance_b = from_b[&id] as i64;

    let row = (distance_a + distance_b - grid_side as i64 + 1) / 2;
    let col = distance_a - row;

    (row, col)
}

fn part1(data: &Data) -> i64 {
    let grid_side = data.len().isqrt();
    let (from_first_corner, from_second_corner) = corner_distances(data, grid_side - 1);

    from_second_corner
        .iter()
        .find(|&(&id, &distance)| {
            distance == grid_side - 1 && from_first_corner.get(&id) == Some(&distance)
        })
        .map(|(&id, _)| id)
        .expect("No middle light found")
}

fn part2(data: &Data, anchors: &[(i64, Pos); 3], target: i64) -> Pos {
    let grid_side = data.len().isqrt();
    let (from_first_corner, from_second_corner) = corner_distances(data, 2 * (grid_side - 1));

    let [(id_1, plane_1), (id_2, plane_2), (id_3, plane_3)] = *anchors;
    let grid_1 = grid_position(id_1, grid_side, &from_first_corner, &from_second_corner);
    let grid_2 = grid_position(id_2, grid_side, &from_first_corner, &from_second_corner);
    let grid_3 = grid_position(id_3, grid_side, &from_first_corner, &from_second_corner);
    let grid_t = grid_position(target, grid_side, &from_first_corner, &from_second_corner);

    let dr2 = grid_2.0 - grid_1.0;
    let dc2 = grid_2.1 - grid_1.1;
    let dr3 = grid_3.0 - grid_1.0;
    let dc3 = grid_3.1 - grid_1.1;

    let d = dr2 * dc3 - dr3 * dc2;
    assert_ne!(d, 0, "anchors lie on one line in the grid");

    let dx2 = plane_2.0 - plane_1.0;
    let dy2 = plane_2.1 - plane_1.1;
    let dx3 = plane_3.0 - plane_1.0;
    let dy3 = plane_3.1 - plane_1.1;

    let ux_d = dx2 * dc3 - dx3 * dc2;
    let vx_d = dx3 * dr2 - dx2 * dr3;
    let uy_d = dy2 * dc3 - dy3 * dc2;
    let vy_d = dy3 * dr2 - dy2 * dr3;

    let drt = grid_t.0 - grid_1.0;
    let dct = grid_t.1 - grid_1.1;

    // Divide only once, at the end, so the result stays exact.
    let x_d = drt * ux_d + dct * vx_d;
    let y_d = drt * uy_d + dct * vy_d;
    debug_assert_eq!(x_d % d, 0, "x is not a whole number");
    debug_assert_eq!(y_d % d, 0, "y is not a whole number");

    let x = plane_1.0 + x_d / d;
    let y = plane_1.1 + y_d / d;

    (x, y)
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
    let (input, anchors, target) = match parse_input_source(arg) {
        DataSource::Sample => (
            include_str!("../sample.txt"),
            SAMPLE_ANCHORS,
            SAMPLE_TARGET_ID,
        ),
        DataSource::Input => (include_str!("../input.txt"), ANCHORS, TARGET_ID),
    };
    let input = input.trim_end();

    // Timings are only meaningful in release builds: cargo run --release -p dayNN
    let start = Instant::now();
    let data = parse(input);
    let parse_time = start.elapsed();

    let start = Instant::now();
    let result1 = part1(&data);
    let part1_time = start.elapsed();

    let start = Instant::now();
    let result2 = part2(&data, &anchors, target);
    let part2_time = start.elapsed();

    println!("Part 1: {result1}");

    let (x, y) = result2;
    println!("Part 2: {x},{y}");

    println!("Parse {parse_time:?} | Part 1 {part1_time:?} | Part 2 {part2_time:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Data {
        parse(include_str!("../sample.txt").trim_end())
    }

    fn sample_5x5() -> Data {
        parse(include_str!("../sample_5x5.txt").trim_end())
    }

    #[test]
    fn part_1_sample() {
        assert_eq!(part1(&sample()), 6);
    }

    #[test]
    fn part_1_5_by_5_grid() {
        assert_eq!(part1(&sample_5x5()), 506);
    }

    #[test]
    fn part_2_sample() {
        assert_eq!(
            part2(&sample(), &SAMPLE_ANCHORS, SAMPLE_TARGET_ID),
            (12, 22)
        );
    }

    /// Same 5x5 grid as `part_1_5_by_5_grid`, but placed on the plane tilted:
    /// one row down moves by (2, 1), one column right by (-1, 2), and the
    /// top-left light `412` sits at (100, 50). Unlike the puzzle's sample, the
    /// step vectors are not axis-aligned and the determinant is not ±1, so
    /// this covers the general case the real input needs.
    #[test]
    fn part_2_5_by_5_tilted_grid() {
        let anchors = [(58, (102, 51)), (61, (101, 58)), (830, (106, 58))];
        assert_eq!(part2(&sample_5x5(), &anchors, 694), (104, 62));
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
