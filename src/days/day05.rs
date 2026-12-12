use std::{collections::HashSet, fmt::Debug};

use regex::Regex;

use crate::helpers;

pub fn solve(filename: &str) {
    let input = helpers::read_file(filename);
    let part_1: u32;
    let part_2: u32;

    // ---
    // funky bespoke input parser so no need to hardcode
    #[derive(Debug)]
    enum Button {
        A { a: u32 },
        MulA { a: u32 },
        DivA { a: u32 },
        AToB { a: u32, b: u32 },
        Oct,
        Bksp,
        NoOp,
    }

    impl Button {
        fn apply(&self, input: u32) -> u32 {
            match self {
                Button::A { a } => input * 10 + a,
                Button::MulA { a } => input * a,
                Button::DivA { a } => input / a,
                Button::AToB { a, b } => input
                    .to_string()
                    .replace(&a.to_string(), &b.to_string())
                    .parse::<u32>()
                    .unwrap(),
                Button::Oct => format!("{:o}", input).parse::<u32>().unwrap(),
                Button::Bksp => input / 10,
                Button::NoOp => input,
            }
        }

        fn apply_with_limit(&self, input: u32) -> u32 {
            let unlimited = self.apply(input);
            if unlimited > 9999 { input } else { unlimited }
        }
    }

    fn parse_input_btns(input: &str) -> Vec<Button> {
        let regex_a = Regex::new(r"\[(?<a>\d+)\]").unwrap();
        let regex_mul_a = Regex::new(r"\[\*(?<a>\d+)\]").unwrap();
        let regex_div_a = Regex::new(r"\[\/(?<a>\d+)\]").unwrap();
        let regex_a_to_b = Regex::new(r"\[(?<a>\d+)->(?<b>\d+)\]").unwrap();
        let regex_oct = Regex::new(r"\[oct\]").unwrap();
        let regex_bksp = Regex::new(r"\[bksp\]").unwrap();

        let mut btns = vec![];

        for i in input.split(" ") {
            let btn = match i {
                i if let Some(caps) = regex_a.captures(i) => Button::A {
                    a: *&caps["a"].parse::<u32>().unwrap(),
                },
                i if let Some(caps) = regex_mul_a.captures(i) => Button::MulA {
                    a: *&caps["a"].parse::<u32>().unwrap(),
                },
                i if let Some(caps) = regex_div_a.captures(i) => Button::DivA {
                    a: *&caps["a"].parse::<u32>().unwrap(),
                },
                i if let Some(caps) = regex_a_to_b.captures(i) => Button::AToB {
                    a: *&caps["a"].parse::<u32>().unwrap(),
                    b: *&caps["b"].parse::<u32>().unwrap(),
                },
                i if regex_oct.is_match(i) => Button::Oct,
                i if regex_bksp.is_match(i) => Button::Bksp,
                _ => panic!("Unknown button {}", i),
            };

            btns.push(btn);
        }

        btns
    }

    // ---

    let mut input_btns = parse_input_btns(&input);

    input_btns.push(Button::NoOp);

    let mut outputs = HashSet::new();

    for btn_1 in &input_btns {
        for btn_2 in &input_btns {
            for btn_3 in &input_btns {
                outputs.insert(btn_3.apply(btn_2.apply(btn_1.apply(0))));
            }
        }
    }

    part_1 = outputs.iter().sum();

    // ---

    let mut all_outputs = HashSet::new();
    all_outputs.insert(0u32);

    let mut old_len = all_outputs.len();
    loop {
        let mut new_outputs = HashSet::new();

        for output in &all_outputs {
            for btn in &input_btns {
                new_outputs.insert(btn.apply_with_limit(*output));
            }
        }

        all_outputs.extend(&new_outputs);

        if old_len == all_outputs.len() {
            break;
        }

        old_len = all_outputs.len();
    }

    part_2 = all_outputs.iter().sum();

    println!("--- Running for Day 5, file: {filename}.txt ---");
    println!("Part 1: {part_1}");
    println!("Part 2: {part_2}");
}
