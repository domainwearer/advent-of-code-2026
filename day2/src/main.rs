// ADVENT OF CODE 2026
// Day 2 - Fulminating Farmland
// Written by domainwearer (email protected) using vim

// EXTERNAL SOURCES CONSULTED:

// NO AI WAS USED IN THE WRITING OF THIS PROGRAM

use std::path::Path;
use std::fs::read_to_string;

mod part_1;

fn main() {
    println!("Hello, world!");
}

// Input format: 
//      a sequence of letters (r, o, y, g, b, v) with no whitespace
fn parse_input(path: &Path) -> String {
    read_to_string(path)
        .unwrap()
        .trim()
        .to_string()
}

// Examples format
//      4 short sequences of letters, one per line
fn parse_examples(path: &Path) -> Vec<String> {
    read_to_string(path)
        .unwrap()
        .lines()
        .map(|s| s.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::part_1::part_1::total_distance;

    #[test]
    fn toy_example_1() {
        let path = Path::new("../inputs/day2/toy_examples.txt");
        let inputs = parse_examples(path);
        
        assert_eq!(total_distance(&inputs[0]), 16);
        assert_eq!(total_distance(&inputs[1]), 11);
        assert_eq!(total_distance(&inputs[2]), 30);
        assert_eq!(total_distance(&inputs[3]), 35);
    }
}
