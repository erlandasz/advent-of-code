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
            let distance: usize = get_distance_between_points(&point, &next_point);
            let direction: i32 = get_direction_between_points(&point, &next_point);
            let found_square: Option<Square> =
                look_for_matching_points(&points, &point, &next_point);

            if found_square.is_some() {
                add_to_known_squares(&mut known_squares, found_square.unwrap());
            }

            //
            // if_points_match_add_to_known_squares()
            //
            // continue
        }
    }
}

fn add_to_known_squares(squares: &mut Vec<Square>, square: Square) -> Option<Square> {
    return None;
}

fn get_distance_between_points(a: &Point, b: &Point) -> usize {
    return 3;
}

fn get_direction_between_points(a: &Point, b: &Point) -> i32 {
    return 1;
}

fn look_for_matching_points(points: &[Point], point_a: &Point, point_b: &Point) -> Option<Square> {
    return None;
}
