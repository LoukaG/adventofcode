// ---------------------------------------------------------
// File Name     : day1.rs
// Author        : Louka Gauthier
// Description   : Rust code to solve the first day of the Advent of Code 2025 challenge
// Date          : 2025-12-01
// ---------------------------------------------------------

use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: {} <input path>", args[0]);
        std::process::exit(1);
    }

    let file = File::open(args[1].clone())?;
    let reader = BufReader::new(file);

    let mut pointer = 50;
    let mut part1 = 0;
    let mut part2 = 0;

    for line in reader.lines() {
        let line = line?;
        let dir = line.chars().next().unwrap();
        let dist: i32 = line[1..].parse()?;

        for _i in 0..dist {
            if dir == 'L' {
                pointer -= 1;
            } else {
                pointer += 1;
            }

            if pointer == 100 {
                pointer = 0;
            } else if pointer == -1 {
                pointer = 99;
            }

            if pointer == 0 {
                part2 += 1;
            }
        }

        if pointer == 0 {
            part1 += 1;
        }
    }

    println!("Part1: Zero crossed {} times", part1);
    println!("Part2: Zero total crossed {} times", part2);

    Ok(())
}
