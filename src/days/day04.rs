use itertools::Itertools;

use crate::helpers;

pub fn solve(filename: &str) {
    let input = helpers::read_file(filename);
    let mut part_1 = 0;
    let mut part_2 = 0;

    // Source - https://stackoverflow.com/a/57032118
    // Posted by JayDepp, modified by community. See post 'Timeline' for change history
    // Retrieved 2026-12-12, License - CC BY-SA 4.0
    fn substring_slicer(str: &str, size: usize) -> Vec<String> {
        str.chars()
            .collect_vec()
            .chunks(size)
            .map(|c| c.iter().collect::<String>())
            .collect_vec()
    }

    for line in input.lines() {
        for size in 1..=line.len() {
            let mut valid = true;
            let mut seen_characters = vec!['?'; size];
            let substrings = substring_slicer(line, size);
            for substring in substrings {
                for (i, c) in substring.chars().enumerate() {
                    if seen_characters[i] == '?' {
                        seen_characters[i] = c;
                    } else {
                        if c != '?' && seen_characters[i] != c {
                            valid = false;
                            break;
                        }
                    }
                }

                if !valid {
                    break;
                }
            }

            if valid {
                part_1 += size;
                break;
            }
        }
    }

    let mega_line = input.lines().join("");

    {
        for size in 1..mega_line.len() {
            let mut valid = true;
            let mut seen_characters = vec!['?'; size];
            let substrings = substring_slicer(&mega_line, size);
            for substring in substrings {
                for (i, c) in substring.chars().enumerate() {
                    if seen_characters[i] == '?' {
                        seen_characters[i] = c;
                    } else {
                        if c != '?' && seen_characters[i] != c {
                            valid = false;
                            break;
                        }
                    }
                }

                if !valid {
                    break;
                }
            }

            if valid {
                part_2 += size;
                break;
            }
        }
    }

    println!("--- Running for Day 0, file: {filename}.txt ---");
    println!("Part 1: {part_1}");
    println!("Part 2: {part_2}");
}
