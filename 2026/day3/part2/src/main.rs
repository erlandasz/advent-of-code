extern crate alloc;

use std::{fs, println};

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

fn get_direction_between_points(a: &Point, b: &Point) -> (i64, i64) {
    (
        b.column as i64 - a.column as i64,
        b.row as i64 - a.row as i64,
    )
}

fn get_distance_between_points(a: &Point, b: &Point) -> i64 {
    let d_col = a.column as i64 - b.column as i64;
    let d_row = a.row as i64 - b.row as i64;

    d_row * d_row + d_col * d_col
}

fn look_for_matching_points(points: &[Point], point_a: &Point, point_b: &Point) -> Option<Square> {
    let distance: i64 = get_distance_between_points(&point_a, &point_b);
    let (d_row, d_col): (i64, i64) = get_direction_between_points(&point_a, &point_b);

    return None;
}
