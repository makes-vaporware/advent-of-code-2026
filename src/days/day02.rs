use crate::helpers;

pub fn solve(filename: &str) {
    let input = helpers::read_file(filename);

    let mut part_1 = 0;

    fn char_to_modulus(ch: char) -> i32 {
        match ch {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("unknown instruction {ch}"),
        }
    }

    let mut freq_count: Vec<i32> = vec![0; 6];

    for char in input.chars() {
        let target = char_to_modulus(char);
        let distance = (target - (part_1 % 6) + 6) % 6;
        if distance == 0 {
            part_1 += 6;
        } else {
            part_1 += distance;
        }

        // tallying now for part 2
        freq_count[target as usize] += 1;
    }

    let mut part_2 = 0;
    part_2 += freq_count[0] * 6;
    let mut m = 0;

    for i in (1..=5).rev() {
        if freq_count[i as usize] > 0 {
            part_2 += (i - (m % 6) + 6) % 6 + ((freq_count[i as usize] - 1) * 6);
            m = i;
        }
    }

    println!("--- Running for Day 2, file: {filename}.txt ---");
    println!("Part 1: {part_1}");
    println!("Part 2: {part_2}");
}
