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

#[derive(Debug, Clone, Copy)]
struct Point {
    row: usize,
    column: usize,
}

#[derive(Debug, Clone, Copy)]
struct Potential {
    point_a: Point,
    point_b: Point,
    distance: usize, // manhatan distance
}

impl Potential {
    fn from_pair(left: Point, right: Point) -> Option<Self> {
        if left.row <= right.row && left.column <= right.column {
            Some(Self {
                point_a: left,
                point_b: right,
                distance: calculate_manhatan_distance(left, right),
            })
        } else {
            None
        }
    }
}

fn calculate_manhatan_distance(a: Point, b: Point) -> usize {
    a.row.abs_diff(b.row) + a.column.abs_diff(b.column)
}

fn main() {
    let grid = read_file("puzzle.txt");
    let mut points: Vec<Point> = Vec::new();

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
}
