// ---------------------------------------------------------
// File Name     : day3.rs
// Author        : Louka Gauthier
// Description   : Rust code to solve the third day of the Advent of Code 2025 challenge
// Date          : 2025-12-03
// ---------------------------------------------------------

use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};

const NUMBER_LENGTH: usize = 12;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: {} <input path>", args[0]);
        std::process::exit(1);
    }

    let file = File::open(args[1].clone())?;
    let reader = BufReader::new(file);

    println!("--- Day 3: Battery Management System ---");

    let mut part1: u32 = 0;
    let mut part2: i64 = 0;

    for line in reader.lines() {
        let line = line?;
        let mut first_num = 1;
        let mut second_num = 1;
        let line_size = line.chars().count();

        let mut numbers = [1; NUMBER_LENGTH];

        for (pos, c) in line.chars().enumerate() {
            let number: u32 = c.to_digit(10).unwrap();

            if number > first_num && pos < (line_size - 1) {
                second_num = 1;
                first_num = number;
            } else if number > second_num {
                second_num = number;
            }

            let mut start = 0;

            if (line_size - pos) < NUMBER_LENGTH {
                start = NUMBER_LENGTH - (line_size - pos);
            }

            let mut is_taken: bool = false;
            for n in start..NUMBER_LENGTH {
                if !is_taken {
                    if numbers[n] < number {
                        numbers[n] = number;
                        is_taken = true;
                    }
                } else {
                    numbers[n] = 1;
                }
            }
        }

        let battery1 = (first_num * 10) + second_num;

        let mut battery2: i64 = 0;

        for n in 0..NUMBER_LENGTH {
            battery2 *= 10;
            battery2 += numbers[n] as i64;
        }

        part1 += battery1;
        part2 += battery2;
    }

    println!("Part1: {} numbers", part1);
    println!("Part2: {} numbers", part2);

    Ok(())
}
