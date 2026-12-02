// ADVENT OF CODE 2026
// Day 1 - Dusty Shed
// Written by domainwearer (email protected) using vim

// EXTERNAL SOURCES CONSULTED:
// Rust by Example (https://doc.rust-lang.org/stable/rust-by-example/)
//      for quick syntax refreshers (my rust is kinda rusty)
// Rust std library docs (https://doc.rust-lang.org/stable/std/)
// The Rust Programming Language (https://doc.rust-lang.org/stable/book)
//      help with modules
// StackOverflow (https://stackoverflow.com/questions/63950197/sort-a-hashmap-by-values-in-rust)

// NO AI WAS USED IN THE WRITING OF THIS PROGRAM

use std::path::Path;
use std::fs::read_to_string;

mod part_1;
mod part_2;

fn main() {
    let ids = parse_input(Path::new("../inputs/day1/input.txt"));

    // Part 1
    let top = crate::part_1::part_1::top_three(&ids);
    dbg!(&top);

    let ans = top[0] * top[1] * top[2];
    println!("{ans}");
    
    // Part 2
    let bottom = crate::part_2::part_2::bottom_three(&ids);
    dbg!(&bottom);

    let ans = bottom[0] * bottom[1] * bottom[2];
    println!("{ans}");
}

// Input format: 
//      a list of ints, one per line
fn parse_input(path: &Path) -> Vec<u32> {
    read_to_string(path)
        .unwrap()
        .lines()
        .map(|s| s.parse::<u32>().unwrap())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toy_example_1() {
        let path = Path::new("../inputs/day1/toy_input.txt");
        let ids = parse_input(path);
        let modes = crate::part_1::part_1::top_three(&ids);
        let ans = modes[0] * modes[1] * modes[2];
        println!("{ans}");
    }

    #[test]
    fn toy_example_2() {
        let path = Path::new("../inputs/day1/toy_input.txt");
        let ids = parse_input(path);
        let modes = crate::part_2::part_2::bottom_three(&ids);
        println!("{:?}", modes);
        let ans = modes[0] * modes[1] * modes[2];
        println!("{ans}");
    }
}
