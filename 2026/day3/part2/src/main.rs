extern crate alloc;

use std::{collections::HashSet, fs, println};

fn read_file(path: &str) -> Vec<Vec<u8>> {
    fs::read_to_string(path)
        .expect("failed to read file")
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.as_bytes().to_vec())
        .collect()
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
struct Point {
    row: usize,
    column: usize,
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
struct Square {
    points: [Point; 4],
}

fn main() {
    let grid = read_file("puzzle.txt");
    let mut points: Vec<Point> = Vec::new();
    let mut known_squares: Vec<Square> = Vec::new();

    for (row, line) in grid.iter().enumerate() {
        for (col, &symbol) in line.iter().enumerate() {
            match symbol {
                b'#' => points.push(Point {
                    row: row,
                    column: col,
                }),
                b'.' => continue,
                _ => {}
            }
        }
    }

    for (index, &point) in points.iter().enumerate() {
        for &next_point in &points[index + 1..] {
            let found_square: Option<Square> =
                look_for_matching_points(&points, &point, &next_point);

            if found_square.is_some() {
                known_squares.push(found_square.unwrap());
            }

            continue;
        }
    }

    let known_square_count: usize = known_squares.len();

    println!("Unique squares: {known_square_count}")
}

fn look_for_matching_points(points: &[Point], point_a: &Point, point_b: &Point) -> Option<Square> {
    //  a & b known
    //  A----B
    //  |    |
    //  |    |
    //  C----D
    //  c & d unknown

    let expected_point_c: (i64, i64) = (0, 0);
    let expected_point_d: (i64, i64) = (0, 0);

    let side: (i64, i64) = (
        point_b.row as i64 - point_a.row as i64,
        point_b.column as i64 - point_a.column as i64,
    );
    let perp = (side.1, -side.0);

    let expected_point_c = (point_a.row as i64 + perp.0, point_a.column as i64 + perp.1);

    return None;
}

fn to_point((row, column): (i64, i64)) -> Option<Point> {
    if row < 0 || column < 0 {
        return None;
    }

    Some(Point {
        row: row as usize,
        column: column as usize,
    })
}
