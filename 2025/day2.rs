// ---------------------------------------------------------
// File Name     : day2.rs
// Author        : Louka Gauthier
// Description   : Rust code to solve the second day of the Advent of Code 2025 challenge
// Date          : 2025-12-02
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

    let mut part1: i64 = 0;
    let mut part2: i64 = 0;

    for line in reader.lines() {
        let line = line?;
        let ranges = line.split(",");

        for range in ranges {
            let mut iter = range.split('-');
            let start: i64 = iter.next().ok_or("missing start")?.parse()?;
            let end: i64 = iter.next().ok_or("missing start")?.parse()?;

            for value in start..=end {
                let value_str = value.to_string();
                let mid = value_str.chars().count() / 2;

                if value_str.chars().count() % 2 == 0 {
                    let first_half: String = value_str.chars().take(mid).collect();
                    let second_half: String = value_str.chars().skip(mid).collect();

                    if first_half == second_half {
                        part1 += value;
                    }
                }

                for i in 1..=mid {
                    let first_part: String = value_str.chars().take(i).collect();

                    let repeat_count = value_str.chars().count() / i;

                    if value_str == first_part.repeat(repeat_count) {
                        part2 += value;
                        break;
                    }
                }
            }
        }
    }

    println!("Part1: {} numbers", part1);
    println!("Part2: {} numbers", part2);

    Ok(())
}
