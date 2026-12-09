#![allow(dead_code)]

// --------------------------
// ---- Helper Functions ----
// --------------------------

use std::fs;

use itertools::Itertools;

// --- File OS ---

pub fn read_file(filename: &str) -> String {
    fs::read_to_string(format!("src\\inputs\\{filename}.txt"))
        .expect(&format!("Couldn't open file {filename}.txt"))
}

// --- Grid Functions ---

pub fn is_within_bounds(i: i32, j: i32, rows: i32, cols: i32) -> bool {
    i >= 0 && i < rows && j >= 0 && j < cols
}

pub fn is_within_bounds_row(i: i32, rows: i32) -> bool {
    i >= 0 && i < rows
}

pub fn is_within_bounds_col(j: i32, cols: i32) -> bool {
    j >= 0 && j < cols
}

#[rustfmt::skip]
/// Returns 4 coordinates: `(i, j)`'s adjacent neighbours.
/// ```
///   O
/// O   O
///   O
/// ```
pub fn get_neighbours_4(i: usize, j: usize, rows: usize, cols: usize) -> Vec<(usize, usize)> {
    let i = i as i32;
    let j = j as i32;
    let rows = rows as i32;
    let cols = cols as i32;

    let is_within_bounds = |i: i32, j: i32| i >= 0 && i < rows && j >= 0 && j < cols;

    vec![
                    (i - 1, j),               
        (i, j - 1),             (i, j + 1),
                    (i + 1, j),                
    ]
    .into_iter()
    .filter(|&(i, j)| is_within_bounds(i, j))
    .map(|(i, j)| (i as usize, j as usize))
    .collect_vec()
}

#[rustfmt::skip]
/// Returns 8 coordinates: `(i, j)`'s adjacent and diagonal neighbours.
/// ```
/// O O O
/// O   O
/// O O O
/// ```
pub fn get_neighbours_8(i: usize, j: usize, rows: usize, cols: usize) -> Vec<(usize, usize)> {
    let i = i as i32;
    let j = j as i32;
    let rows = rows as i32;
    let cols = cols as i32;

    let is_within_bounds = |i: i32, j: i32| i >= 0 && i < rows && j >= 0 && j < cols;

    vec![
        (i - 1, j - 1), (i - 1, j    ), (i - 1, j + 1),
        (i    , j - 1),                 (i    , j + 1),
        (i + 1, j - 1), (i + 1, j    ), (i + 1, j + 1),
    ]
    .into_iter()
    .filter(|&(i, j)| is_within_bounds(i, j))
    .map(|(i, j)| (i as usize, j as usize))
    .collect_vec()
}

#[rustfmt::skip]
/// Returns 9 coordinates: `(i, j)` + adjacent and diagonal neighbours.
/// ```
/// O O O
/// O O O
/// O O O
/// ```
pub fn get_neighbours_9(i: usize, j: usize, rows: usize, cols: usize) -> Vec<(usize, usize)> {
    let i = i as i32;
    let j = j as i32;
    let rows = rows as i32;
    let cols = cols as i32;

    let is_within_bounds = |i: i32, j: i32| i >= 0 && i < rows && j >= 0 && j < cols;

    vec![
        (i - 1, j - 1), (i - 1, j    ), (i - 1, j + 1),
        (i    , j - 1), (i    , j    ), (i    , j + 1),
        (i + 1, j - 1), (i + 1, j    ), (i + 1, j + 1),
    ]
    .into_iter()
    .filter(|&(i, j)| is_within_bounds(i, j))
    .map(|(i, j)| (i as usize, j as usize))
    .collect_vec()
}

pub fn make_char_grid(input: &String) -> Vec<Vec<char>> {
    input
        .lines()
        .map(|line| line.chars().collect_vec())
        .collect_vec()
}

pub fn get_grid_dimensions<T>(grid: &Vec<Vec<T>>) -> (usize, usize) {
    (grid.len(), grid[0].len())
}

pub fn print_grid<T: std::fmt::Display>(grid: &Vec<Vec<T>>) {
    let (rows, cols) = get_grid_dimensions(&grid);
    for i in 0..rows {
        for j in 0..cols {
            print!("{}", grid[i][j]);
        }
        println!();
    }
}

pub fn euclidean_distance_3d((x1, y1, z1): (i64, i64, i64), (x2, y2, z2): (i64, i64, i64)) -> f64 {
    (((x2 - x1).pow(2) + (y2 - y1).pow(2) + (z2 - z1).pow(2)) as f64).sqrt()
}
