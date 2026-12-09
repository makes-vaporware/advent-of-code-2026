use std::env;

use itertools::Itertools;

mod days;
mod helpers;

fn main() {
    let args = env::args().collect_vec();

    if args.len() < 2 {
        println!("Usage: cargo run -- <input_filename> (e.g. 01A)")
    } else {
        match &args[1].as_str()[..2] {
            "01" => days::day01::solve(args[1].as_str()),
            // "02" => days::day02::solve(args[1].as_str()),
            // "03" => days::day03::solve(args[1].as_str()),
            // "04" => days::day04::solve(args[1].as_str()),
            // "05" => days::day05::solve(args[1].as_str()),
            // "06" => days::day06::solve(args[1].as_str()),
            // "07" => days::day07::solve(args[1].as_str()),
            // "08" => days::day08::solve(args[1].as_str()),
            _ => panic!("Unknown day! Days accepted: 01 to 12"),
        };
    }
}
