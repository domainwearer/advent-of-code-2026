// ADVENT OF CODE 2026
// Day 2 - Fulminating Farmland
// Written by domainwearer (email protected) using vim

// EXTERNAL SOURCES CONSULTED:
// - Rust by Example (https://doc.rust-lang.org/stable/rust-by-example/)
// - Rust std library docs (https://doc.rust-lang.org/stable/std/)
// - The Rust Programming Language (https://doc.rust-lang.org/stable/book)
// - StackOverflow
// (https://stackoverflow.com/questions/21439346/how-can-i-generate-a-list-of-all-possible-permutations-of-several-letters)

// NO AI WAS USED IN THE WRITING OF THIS PROGRAM

use std::path::Path;
use std::fs::read_to_string;

mod part_1;
mod part_2;

fn main() {
    let path = Path::new("../inputs/day2/input.txt");
    let input = parse_input(path);

    // Part 1
    let distance = crate::part_1::part_1::total_distance(&input);
    println!("Part 1 distance: {}", distance);

    // Part 2
    let sorted = crate::part_2::part_2::rearrange_letters(&input);
    let distance = crate::part_1::part_1::total_distance(&sorted);
    println!("Maximum distance: {}", distance);
}

// Input format: 
//      a long sequence of letters (r, o, y, g, b, v)
fn parse_input(path: &Path) -> String {
    read_to_string(path)
        .unwrap()
        .trim()
        .to_string()
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::part_1::part_1::total_distance;
    
    // ------------ PART 1 TESTS ------------
    
    // Examples format
    //      4 short sequences of letters, one per line
    fn parse_examples(path: &Path) -> Vec<String> {
        read_to_string(path)
            .unwrap()
            .lines()
            .map(|s| s.to_string())
            .collect()
    }

    // Check that clock_distance() uses the right formula
    // See raw_notes.md for the hand-drawn table
    // Requires --show-output option, e.g.
    //      `cargo test -- --show-output clock_distance_test`
    use crate::part_1::part_1::clock_distance;
    #[test]
    fn clock_distance_test() {
        for s in 1..=6 {
            for i in 1..=6 {
                print!("{} ", clock_distance(s, i));
            }
            println!();
        }
    }

    #[test]
    fn toy_example_1() {
        let path = Path::new("../inputs/day2/toy_examples.txt");
        let inputs = parse_examples(path);
        
        assert_eq!(total_distance(&inputs[0]), 16);
        assert_eq!(total_distance(&inputs[1]), 11);
        assert_eq!(total_distance(&inputs[2]), 30);
        assert_eq!(total_distance(&inputs[3]), 35);
    }

    use std::fs::File;
    use std::io::{prelude::*, BufReader};

    // ------------ PART 2 TESTS ------------

    #[test]
    // Sanity check that the maximum distance for groovyyoyo is 55
    // See playground.py for groovyyoyo.txt code
    fn brute_force() {
        let path = Path::new("./groovyyoyo.txt");
        let file = File::open(path).expect("Error: file not found");
        let reader = BufReader::new(file);

        let mut max = 0;
        for line in reader.lines() {
            let input = line.unwrap();
            let d = total_distance(&input);
            if d > max {
                println!("total distance of {} -> {}     # new max!", input, d);
                max = d;
            }
        }
    }

    use crate::part_2::part_2::rearrange_letters;

    #[test]
    fn toy_example_2() {
        let path = Path::new("../inputs/day2/toy_examples_2.txt");
        let inputs = parse_examples(path);
        
        let results = [32, 33, 55, 103];
        for i in 0..inputs.len() {
            let r = rearrange_letters(&inputs[i]);
            let d = total_distance(&r);
            assert_eq!(d, results[i]);
        }
    }

}
