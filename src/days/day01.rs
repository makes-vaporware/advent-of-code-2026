use std::collections::HashMap;

use itertools::Itertools;

use crate::helpers;

pub fn solve(filename: &str) {
    let input = helpers::read_file(filename);

    let mut freq_count: HashMap<&str, u64> = HashMap::new();

    for line in input.lines() {
        *freq_count.entry(line).or_default() += 1;
    }

    let mut v = freq_count.into_iter().collect_vec();

    // desc order for part 1
    v.sort_by(|(_, a), (_, b)| b.cmp(a));

    let mut part_1 = 1;
    v[0..3].into_iter().for_each(|(n, _)| {
        part_1 *= n.parse::<u64>().unwrap_or(0);
    });

    // asc order for part 2
    v.reverse();

    let mut part_2 = 1;
    v[0..3].into_iter().for_each(|(n, _)| {
        part_2 *= n.parse::<u64>().unwrap_or(0);
    });

    println!("--- Running for Day 1, file: {filename}.txt ---");
    println!("Part 1: {part_1}");
    println!("Part 2: {part_2}");
}
