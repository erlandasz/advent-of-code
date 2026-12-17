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
struct Potential {
    top_left: usize,
    top_right: usize,
    line_number: usize,
}

impl Potential {
    fn width(&self) -> usize {
        self.top_right - self.top_left
    }
}

#[derive(Debug, Clone, Copy)]
struct Rectangle {
    top: Potential,
    bottom_line: usize,
}

impl Rectangle {
    fn height(&self) -> usize {
        self.bottom_line - self.top.line_number
    }

    fn is_square(&self) -> bool {
        self.top.width() == self.height()
    }

    fn from_pair(top: Potential, bottom: Potential) -> Option<Self> {
        if top.top_left == bottom.top_left
            && top.top_right == bottom.top_right
            && bottom.line_number > top.line_number
        {
            Some(Self {
                top,
                bottom_line: bottom.line_number,
            })
        } else {
            None
        }
    }
}

fn main() {
    let grid = read_file("puzzle.txt");
    let mut potentials: Vec<Potential> = Vec::new();

    for (row, line) in grid.iter().enumerate() {
        let mut starting_points: Vec<usize> = Vec::new();

        for (col, &symbol) in line.iter().enumerate() {
            match symbol {
                b'#' => starting_points.push(col),
                b'.' => continue,
                _ => {}
            }
        }

        for (i, &a) in starting_points.iter().enumerate() {
            for &b in &starting_points[i + 1..] {
                potentials.push(Potential {
                    top_left: a,
                    top_right: b,
                    line_number: row,
                });
            }
        }
    }

    let potentials_count: usize = potentials.len(); // 10985
    let mut total_square_count: usize = 0;

    for &p in &potentials {
        let rectangles1: Vec<Rectangle> = potentials
            .iter()
            .filter_map(|&p2| Rectangle::from_pair(p, p2))
            .collect();

        let square_count = rectangles1.iter().filter(|r| r.is_square()).count();

        total_square_count += square_count;
    }

    println!("squares: {total_square_count}, out of potential: {potentials_count}");
}
