use std::collections::{BTreeSet, HashSet};

use crate::helpers::{self, get_grid_dimensions, is_within_bounds, make_char_grid};

pub fn solve(filename: &str) {
    let input = helpers::read_file(filename);
    let grid = make_char_grid(&input);
    let (rows, cols) = get_grid_dimensions(&grid);

    type Square = BTreeSet<(i32, i32)>;
    let mut squares_p1: HashSet<Square> = HashSet::new();
    let mut squares_p2: HashSet<Square> = HashSet::new();

    // O(n^4)
    for a in 0..rows {
        for b in 0..cols {
            if grid[a][b] == '#' {
                for c in a..rows {
                    for d in b..cols {
                        // can't have two corners be the same spot
                        if (a, b) == (c, d) {
                            continue;
                        }

                        let (a0, b0, c0, d0, rows0, cols0) = (
                            a as i32,
                            b as i32,
                            c as i32,
                            d as i32,
                            rows as i32,
                            cols as i32,
                        );

                        if vec![
                            (c0, d0),
                            (a0 + b0 - d0, -a0 + b0 + c0),
                            (b0 + c0 - d0, -a0 + c0 + d0),
                        ]
                        .iter()
                        .all(|(x, y)| is_within_bounds(*x, *y, rows0, cols0))
                        {
                            if vec![
                                grid[(c0) as usize][d0 as usize],
                                grid[(a0 + b0 - d0) as usize][(-a0 + b0 + c0) as usize],
                                grid[(b0 + c0 - d0) as usize][(-a0 + c0 + d0) as usize],
                            ]
                            .iter()
                            .all(|&x| x == '#')
                            {
                                let sq = Square::from([
                                    (a0, b0),
                                    (c0, d0),
                                    (a0 + b0 - d0, -a0 + b0 + c0),
                                    (b0 + c0 - d0, -a0 + c0 + d0),
                                ]);

                                // no diagonals for part 1
                                if d == b {
                                    squares_p1.insert(sq.clone());
                                }

                                squares_p2.insert(sq.clone());
                            }
                        }
                    }
                }
            }
        }
    }

    let part_1 = squares_p1.len();
    let part_2 = squares_p2.len();

    println!("--- Running for Day 3, file: {filename}.txt ---");
    println!("Part 1: {part_1}");
    println!("Part 2: {part_2}");
}
