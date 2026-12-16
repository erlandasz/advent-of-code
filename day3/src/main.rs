use std::fs;

fn read_file(path: &str) -> Vec<Vec<u8>> {
    fs::read_to_string(path)
        .expect("failed to read file")
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.as_bytes().to_vec())
        .collect()
}

// # - tree
// . - empty

fn main() {
    let grid = read_file("puzzle.txt");
    let rows = grid.len();
    let cols = grid.first().map_or(0, Vec::len);

    println!("Loaded {rows}x{cols} grid");
}
